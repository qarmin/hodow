//! The catalogue: every scene with the level it is judged at.

pub mod build;
mod exact;
mod mesh;
mod scene3d;

use crate::diff::Level;
use crate::scene::Scene;

pub struct SceneSpec {
    pub name: &'static str,
    pub level: Level,
    /// How many different frames the animation has; 1 for a still scene
    pub frames: u32,
    pub build: fn(u32) -> Scene,
}

pub fn catalogue() -> Vec<SceneSpec> {
    let mut all = exact::specs();
    all.extend(scene3d::specs());
    all
}

pub fn find(name: &str) -> Option<SceneSpec> {
    catalogue().into_iter().find(|s| s.name == name)
}
