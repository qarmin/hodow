//! `hodow render` - draws scenes with a graphics API and checks every frame against the CPU reference.
//!
//! Each frame is drawn by a worker process (`--worker`): a driver that crashes or hangs is a finding, not the end of the
//! run. The worker saves the images of a failed frame into the run's folder and prints one `@render` line.

mod worker;

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use hodow_common::{Finding, Verdict};
use hodow_render::scenes::{self, SceneSpec};
use hodow_render::verify;
use log::{error, info};

use crate::cli::{RenderApi, RenderArgs};
use crate::session::Session;

const CASE_TIMEOUT: Duration = Duration::from_secs(60);
const POLL: Duration = Duration::from_millis(20);
const NOT_SUPPORTED_EXIT: i32 = 2;

pub fn process_render(args: &RenderArgs) {
    if args.worker {
        std::process::exit(worker::run(args));
    }
    let specs = selected_scenes(&args.scenes);
    if specs.is_empty() {
        error!("no scene matches {:?}; they are: {}", args.scenes, scene_names());
        std::process::exit(1);
    }
    let session = Session::start(
        "render",
        &format!("Rendering: {} scenes through {}", specs.len(), args.api.label()),
        &std::env::args().skip(1).collect::<Vec<_>>(),
    );
    let out_dir = session.run_dir();
    let mut failed = false;
    for spec in &specs {
        for frame in verify::sample_frames(spec, args.frames) {
            let finding = run_case(args, spec, frame, out_dir.as_deref());
            failed |= finding.verdict.is_failure();
            emit(&session, finding);
        }
    }
    session.finish(None);
    if failed {
        std::process::exit(1);
    }
}

fn scene_names() -> String {
    scenes::catalogue()
        .iter()
        .map(|s| s.name)
        .collect::<Vec<_>>()
        .join(", ")
}

fn selected_scenes(wanted: &[String]) -> Vec<SceneSpec> {
    scenes::catalogue()
        .into_iter()
        .filter(|s| wanted.is_empty() || wanted.iter().any(|w| s.name.contains(w.as_str())))
        .collect()
}

fn case_name(api: RenderApi, scene: &str, frame: u32, frames: u32) -> String {
    if frames > 1 {
        format!("{}/{scene}#{frame}", api.key())
    } else {
        format!("{}/{scene}", api.key())
    }
}

fn run_case(args: &RenderArgs, spec: &SceneSpec, frame: u32, out_dir: Option<&Path>) -> Finding {
    let name = case_name(args.api, spec.name, frame, spec.frames);
    let started = Instant::now();
    let mut finding = match spawn_worker(args, spec, frame, out_dir) {
        Ok(result) => finding_of(&name, result),
        Err(e) => Finding::new(&name, Verdict::Crashed).detail(e),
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

fn finding_of(name: &str, end: WorkerEnd) -> Finding {
    match end {
        WorkerEnd::Line(report) => {
            let verdict = if report.passed {
                Verdict::Passed
            } else {
                Verdict::Failed
            };
            Finding::new(name, verdict).detail(report.detail)
        }
        WorkerEnd::NotSupported(why) => Finding::new(name, Verdict::NotSupported).detail(why),
        WorkerEnd::TimedOut => {
            Finding::new(name, Verdict::TimedOut).detail(format!("no answer in {} s", CASE_TIMEOUT.as_secs()))
        }
        WorkerEnd::Died(how) => Finding::new(name, Verdict::Crashed).detail(how),
    }
}

fn spawn_worker(args: &RenderArgs, spec: &SceneSpec, frame: u32, out_dir: Option<&Path>) -> Result<WorkerEnd, String> {
    let exe = std::env::current_exe().map_err(|e| format!("cannot find this program: {e}"))?;
    let mut command = Command::new(exe);
    command
        .args([
            "render",
            "--worker",
            "--api",
            args.api.key(),
            "--scene",
            spec.name,
            "--frame",
            &frame.to_string(),
        ])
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
        if started.elapsed() > CASE_TIMEOUT {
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
