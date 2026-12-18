//! One frame in its own process: draw, compare, save the images of a failure, print the result line.

use std::path::Path;

use hodow_render::diff::{self, Level};
use hodow_render::gl::Framebuffer;
use hodow_render::image::{self, Image};
use hodow_render::scenes;
use hodow_render::verify::{self, Backend};
use serde::{Deserialize, Serialize};

use crate::cli::{RenderApi, RenderArgs};

const LINE_PREFIX: &str = "@render ";
const NOT_SUPPORTED_EXIT: i32 = 2;

#[derive(Serialize, Deserialize)]
pub struct Report {
    pub supported: bool,
    pub passed: bool,
    pub detail: String,
}

impl Report {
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
    let (Some(name), Some(frame)) = (args.scenes.first(), args.frame) else {
        eprintln!("the worker needs --scene and --frame");
        return 1;
    };
    let Some(spec) = scenes::find(name) else {
        eprintln!("no scene named {name}");
        return 1;
    };
    let backend = match open_backend(args.api) {
        Ok(backend) => backend,
        Err(why) => {
            Report {
                supported: false,
                passed: false,
                detail: why,
            }
            .print();
            return NOT_SUPPORTED_EXIT;
        }
    };
    let level = match (spec.level, args.blob_fraction) {
        (Level::Blob { .. }, Some(max_fraction)) => Level::Blob { max_fraction },
        (level, _) => level,
    };
    let report = match verify::verify(backend.as_ref(), &spec, frame, level) {
        Ok(outcome) => {
            let passed = outcome.verdict.is_ok();
            if !passed && let Some(dir) = &args.out_dir {
                save_failure(
                    dir,
                    &format!("{}_f{frame}", spec.name),
                    &outcome.got,
                    &outcome.reference,
                );
            }
            Report {
                supported: true,
                passed,
                detail: format!("{} - {}", backend.label(), outcome.verdict.unwrap_or_else(|e| e)),
            }
        }
        Err(why) => Report {
            supported: true,
            passed: false,
            detail: format!("{} - {why}", backend.label()),
        },
    };
    report.print();
    0
}

fn open_backend(api: RenderApi) -> Result<Box<dyn Backend>, String> {
    match api {
        RenderApi::Gl => open_gl(Framebuffer::Offscreen),
        RenderApi::GlDefault => open_gl(Framebuffer::Default),
    }
}

fn open_gl(kind: Framebuffer) -> Result<Box<dyn Backend>, String> {
    hodow_render::gl::Session::open(kind).map(|s| Box::new(s) as Box<dyn Backend>)
}

fn save_failure(dir: &Path, stem: &str, got: &Image, reference: &Image) {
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
