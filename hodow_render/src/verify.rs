//! Drawing one frame of one scene with a backend and judging it against the reference.

use crate::diff::{self, Diff, Level};
use crate::image::Image;
use crate::reference;
use crate::scene::Scene;
use crate::scenes::SceneSpec;

/// A graphics API that can draw a scene into an image
pub trait Backend {
    fn label(&self) -> String;
    fn render(&self, scene: &Scene) -> Result<Image, String>;
}

pub struct Outcome {
    pub got: Image,
    pub reference: Image,
    pub diff: Diff,
    /// `Ok` with the summary, or `Err` with why the frame is wrong
    pub verdict: Result<String, String>,
}

pub fn verify(backend: &dyn Backend, spec: &SceneSpec, frame: u32, level: Level) -> Result<Outcome, String> {
    let scene = (spec.build)(frame);
    let got = backend.render(&scene)?;
    let reference = reference::render(&scene);
    let diff = diff::compare(&got, &reference)?;
    let verdict = diff.judge(level);
    Ok(Outcome {
        got,
        reference,
        diff,
        verdict,
    })
}

/// The frames of an animated scene worth checking: the first, the middle and the last, or the only one
pub fn sample_frames(spec: &SceneSpec, wanted: u32) -> Vec<u32> {
    let last = spec.frames.saturating_sub(1);
    let count = wanted.clamp(1, spec.frames.max(1));
    let mut frames: Vec<u32> = (0..count)
        .map(|i| if count == 1 { 0 } else { last * i / (count - 1) })
        .collect();
    frames.dedup();
    frames
}

/// The reference itself as a backend: the baseline that needs no graphics API, and what a test breaks on purpose
pub struct Cpu;

impl Backend for Cpu {
    fn label(&self) -> String {
        "CPU reference".into()
    }

    fn render(&self, scene: &Scene) -> Result<Image, String> {
        Ok(reference::render(scene))
    }
}
