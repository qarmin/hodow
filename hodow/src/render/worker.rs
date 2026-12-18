//! One case in its own process: draw, compare, save the images of a failure, print the result line.

use std::path::Path;
use std::time::Duration;

use hodow_render::bench::{self, Options, Stop};
use hodow_render::diff::{self, Level};
use hodow_render::gl::Framebuffer;
use hodow_render::image::{self, Image};
use hodow_render::scenes;
use hodow_render::verify::{self, Backend};
use serde::{Deserialize, Serialize};

use crate::cli::{RenderApi, RenderArgs, RenderMode};

const LINE_PREFIX: &str = "@render ";
const NOT_SUPPORTED_EXIT: i32 = 2;

#[derive(Serialize, Deserialize)]
pub struct Report {
    pub supported: bool,
    pub passed: bool,
    pub detail: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

impl Report {
    fn new(passed: bool, detail: String) -> Self {
        Self {
            supported: true,
            passed,
            detail,
            value: None,
        }
    }

    pub fn parse(line: &str) -> Option<Self> {
        serde_json::from_str(line.strip_prefix(LINE_PREFIX)?).ok()
    }

    fn print(&self) {
        if let Ok(json) = serde_json::to_string(self) {
            println!("{LINE_PREFIX}{json}");
        }
    }
}

pub fn run(args: &RenderArgs) -> i32 {
    let Some(name) = args.scenes.first() else {
        eprintln!("the worker needs --scene");
        return 1;
    };
    let backend = match open_backend(args.api) {
        Ok(backend) => backend,
        Err(why) => {
            Report {
                supported: false,
                ..Report::new(false, why)
            }
            .print();
            return NOT_SUPPORTED_EXIT;
        }
    };
    let report = match args.mode {
        RenderMode::Verify => verify_frame(args, name, backend.as_ref()),
        RenderMode::Bench | RenderMode::Soak => timed(args, name, backend.as_ref()),
    };
    match report {
        Ok(report) => {
            report.print();
            0
        }
        Err(why) => {
            eprintln!("{why}");
            1
        }
    }
}

fn blob_level(level: Level, override_fraction: Option<f64>) -> Level {
    match (level, override_fraction) {
        (Level::Blob { .. }, Some(max_fraction)) => Level::Blob { max_fraction },
        (level, _) => level,
    }
}

fn verify_frame(args: &RenderArgs, name: &str, backend: &dyn Backend) -> Result<Report, String> {
    let spec = scenes::find(name).ok_or_else(|| format!("no scene named {name}"))?;
    let frame = args.frame.ok_or("the worker needs --frame")?;
    let level = blob_level(spec.level, args.blob_fraction);
    Ok(match verify::verify(backend, &spec, frame, level) {
        Ok(outcome) => {
            let passed = outcome.verdict.is_ok();
            if !passed && let Some(dir) = &args.out_dir {
                save_frame(
                    dir,
                    &format!("{}_f{frame}", spec.name),
                    &outcome.got,
                    &outcome.reference,
                );
            }
            Report::new(
                passed,
                format!("{} - {}", backend.label(), outcome.verdict.unwrap_or_else(|e| e)),
            )
        }
        Err(why) => Report::new(false, format!("{} - {why}", backend.label())),
    })
}

fn timed(args: &RenderArgs, name: &str, backend: &dyn Backend) -> Result<Report, String> {
    let spec = scenes::find_bench(name).ok_or_else(|| format!("no benchmark scene named {name}"))?;
    let stop = match args.mode {
        RenderMode::Soak => Stop::After(Duration::from_secs(args.secs)),
        _ => Stop::Frames(args.bench_frames),
    };
    let options = Options {
        stop,
        verify_every: args.verify_every,
    };
    Ok(
        match bench::run(
            backend,
            &spec.scene,
            blob_level(spec.level, args.blob_fraction),
            &options,
        ) {
            Ok(report) => {
                if let Some(dir) = &args.out_dir {
                    for wrong in &report.wrong {
                        if let Some(picture) = &wrong.picture {
                            save_frame(dir, &format!("{}_f{}", name, wrong.frame), picture, &report.reference);
                        }
                    }
                }
                let mut result = Report::new(report.passed(), format!("{} - {}", backend.label(), report.summary()));
                result.value = Some(format!("{:.3}", report.cpu.median.as_secs_f64() * 1000.0));
                result
            }
            Err(why) => Report::new(false, format!("{} - {why}", backend.label())),
        },
    )
}

fn open_backend(api: RenderApi) -> Result<Box<dyn Backend>, String> {
    match api {
        RenderApi::Gl => open_gl(Framebuffer::Offscreen),
        RenderApi::GlDefault => open_gl(Framebuffer::Default),
        RenderApi::Vulkan => hodow_render::vulkan::Session::open().map(|s| Box::new(s) as Box<dyn Backend>),
    }
}

fn open_gl(kind: Framebuffer) -> Result<Box<dyn Backend>, String> {
    hodow_render::gl::Session::open(kind).map(|s| Box::new(s) as Box<dyn Backend>)
}

/// File names in a run's folder are limited to letters, digits, `-`, `_` and `.`
fn file_stem(stem: &str) -> String {
    stem.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn save_frame(dir: &Path, stem: &str, got: &Image, reference: &Image) {
    let stem = file_stem(stem);
    for (suffix, picture) in [
        ("got", got.clone()),
        ("ref", reference.clone()),
        ("diff", diff::diff_image(got, reference)),
    ] {
        let path = dir.join(format!("{stem}.{suffix}.png"));
        if let Err(e) = image::write_png(&path, &picture) {
            eprintln!("cannot save {}: {e}", path.display());
        }
    }
}
