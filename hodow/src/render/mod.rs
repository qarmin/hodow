//! `hodow render` - draws scenes with a graphics API and checks every frame against the CPU reference.
//!
//! Each case (a frame to verify, a benchmark step, a soak) is run by a worker process (`--worker`): a driver that crashes or
//! hangs is a finding, not the end of the run. The worker saves the images of a wrong frame into the run's folder and prints
//! one `@render` line.

mod worker;

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use hodow_common::{Finding, Verdict};
use hodow_render::{scenes, verify};
use log::{error, info};

use crate::cli::{RenderArgs, RenderMode};
use crate::session::Session;

const CASE_TIMEOUT: Duration = Duration::from_secs(60);
/// Slack on top of the time a soak is asked to run, for the process to start and the last frame to be judged
const SOAK_SLACK: Duration = Duration::from_secs(60);
const BENCH_TIMEOUT: Duration = Duration::from_secs(180);
const POLL: Duration = Duration::from_millis(20);
const NOT_SUPPORTED_EXIT: i32 = 2;
/// The scene a soak draws, by a part of its name
const SOAK_SCENE: &str = "640x480";

struct Case {
    name: String,
    scene: String,
    frame: u32,
    timeout: Duration,
}

pub fn process_render(args: &RenderArgs) {
    if args.worker {
        std::process::exit(worker::run(args));
    }
    let cases = cases(args);
    if cases.is_empty() {
        error!(
            "no scene matches {:?}; they are: {}",
            args.scenes,
            scene_names(args.mode)
        );
        std::process::exit(1);
    }
    let session = Session::start(
        "render",
        &format!(
            "Rendering ({}): {} cases through {}",
            args.mode.key(),
            cases.len(),
            args.api.label()
        ),
        &std::env::args().skip(1).collect::<Vec<_>>(),
    );
    let out_dir = session.run_dir();
    let mut failed = false;
    for case in &cases {
        let finding = run_case(args, case, out_dir.as_deref());
        failed |= finding.verdict.is_failure();
        emit(&session, finding);
    }
    session.finish(None);
    if failed {
        std::process::exit(1);
    }
}

fn matches(name: &str, wanted: &[String]) -> bool {
    wanted.is_empty() || wanted.iter().any(|w| name.contains(w.as_str()))
}

fn scene_names(mode: RenderMode) -> String {
    match mode {
        RenderMode::Verify => scenes::catalogue()
            .iter()
            .map(|s| s.name.to_string())
            .collect::<Vec<_>>()
            .join(", "),
        RenderMode::Bench | RenderMode::Soak => scenes::bench_catalogue()
            .into_iter()
            .map(|s| s.name)
            .collect::<Vec<_>>()
            .join(", "),
    }
}

fn cases(args: &RenderArgs) -> Vec<Case> {
    let api = args.api.key();
    match args.mode {
        RenderMode::Verify => scenes::catalogue()
            .into_iter()
            .filter(|s| matches(s.name, &args.scenes))
            .flat_map(|spec| {
                verify::sample_frames(&spec, args.frames)
                    .into_iter()
                    .map(move |frame| Case {
                        name: if spec.frames > 1 {
                            format!("{api}/{}#{frame}", spec.name)
                        } else {
                            format!("{api}/{}", spec.name)
                        },
                        scene: spec.name.to_string(),
                        frame,
                        timeout: CASE_TIMEOUT,
                    })
            })
            .collect(),
        RenderMode::Bench => scenes::bench_catalogue()
            .into_iter()
            .filter(|s| matches(&s.name, &args.scenes))
            .map(|s| Case {
                name: format!("{api}/bench/{}", s.name),
                scene: s.name,
                frame: 0,
                timeout: BENCH_TIMEOUT,
            })
            .collect(),
        RenderMode::Soak => {
            let wanted = if args.scenes.is_empty() {
                vec![SOAK_SCENE.to_string()]
            } else {
                args.scenes.clone()
            };
            scenes::bench_catalogue()
                .into_iter()
                .find(|s| matches(&s.name, &wanted))
                .map(|s| Case {
                    name: format!("{api}/soak/{}", s.name),
                    scene: s.name,
                    frame: 0,
                    timeout: Duration::from_secs(args.secs) + SOAK_SLACK,
                })
                .into_iter()
                .collect()
        }
    }
}

fn run_case(args: &RenderArgs, case: &Case, out_dir: Option<&Path>) -> Finding {
    let started = Instant::now();
    let mut finding = match spawn_worker(args, case, out_dir) {
        Ok(end) => finding_of(case, end),
        Err(e) => Finding::new(&case.name, Verdict::Crashed).detail(e),
    };
    finding.duration_us = Some(u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX));
    finding
}

enum WorkerEnd {
    Line(worker::Report),
    NotSupported(String),
    TimedOut,
    Died(String),
}

fn finding_of(case: &Case, end: WorkerEnd) -> Finding {
    let name = &case.name;
    match end {
        WorkerEnd::Line(report) => {
            let verdict = if report.passed {
                Verdict::Passed
            } else {
                Verdict::Failed
            };
            let mut finding = Finding::new(name, verdict).detail(report.detail);
            finding.value = report.value;
            finding
        }
        WorkerEnd::NotSupported(why) => Finding::new(name, Verdict::NotSupported).detail(why),
        WorkerEnd::TimedOut => {
            Finding::new(name, Verdict::TimedOut).detail(format!("no answer in {} s", case.timeout.as_secs()))
        }
        WorkerEnd::Died(how) => Finding::new(name, Verdict::Crashed).detail(how),
    }
}

fn spawn_worker(args: &RenderArgs, case: &Case, out_dir: Option<&Path>) -> Result<WorkerEnd, String> {
    let exe = std::env::current_exe().map_err(|e| format!("cannot find this program: {e}"))?;
    let mut command = Command::new(exe);
    command
        .args([
            "render",
            "--worker",
            "--api",
            args.api.key(),
            "--mode",
            args.mode.key(),
            "--scene",
            &case.scene,
        ])
        .args(["--frame", &case.frame.to_string()])
        .args([
            "--secs",
            &args.secs.to_string(),
            "--bench-frames",
            &args.bench_frames.to_string(),
        ])
        .args(["--verify-every", &args.verify_every.to_string()])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());
    if let Some(dir) = out_dir {
        command.arg("--out-dir").arg(dir);
    }
    if let Some(fraction) = args.blob_fraction {
        command.arg("--blob-fraction").arg(fraction.to_string());
    }
    let mut child = command.spawn().map_err(|e| format!("cannot start the worker: {e}"))?;
    let mut stdout = child.stdout.take().ok_or("no worker output")?;
    let reader = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = stdout.read_to_string(&mut text);
        text
    });
    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            break status;
        }
        if started.elapsed() > case.timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Ok(WorkerEnd::TimedOut);
        }
        std::thread::sleep(POLL);
    };
    let text = reader.join().unwrap_or_default();
    if let Some(report) = text.lines().find_map(worker::Report::parse) {
        return Ok(if report.supported {
            WorkerEnd::Line(report)
        } else {
            WorkerEnd::NotSupported(report.detail)
        });
    }
    Ok(match status.code() {
        Some(NOT_SUPPORTED_EXIT) => WorkerEnd::NotSupported("the worker found no usable driver".into()),
        Some(code) => WorkerEnd::Died(format!("the worker exited with code {code} and no result")),
        None => WorkerEnd::Died(signal_description(&status)),
    })
}

#[cfg(unix)]
fn signal_description(status: &std::process::ExitStatus) -> String {
    use std::os::unix::process::ExitStatusExt;
    status.signal().map_or_else(
        || "the worker died".into(),
        |signal| format!("the worker was killed by signal {signal}"),
    )
}

#[cfg(not(unix))]
fn signal_description(_: &std::process::ExitStatus) -> String {
    "the worker died".into()
}

fn emit(session: &Session, finding: Finding) {
    let line = format!(
        "{:<12} {}{}",
        format!("{:?}", finding.verdict),
        finding.name,
        finding
            .detail
            .as_deref()
            .map_or_else(String::new, |d| format!(" - {d}"))
    );
    if finding.verdict.is_failure() {
        error!("{line}");
    } else {
        info!("{line}");
    }
    session.reporter().finding(finding);
}
