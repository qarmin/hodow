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

/// A scene at one step of the load a benchmark raises: resolution and the number of triangles together
pub struct BenchScene {
    pub name: String,
    pub level: Level,
    pub scene: Scene,
}

const BENCH_STEPS: [(u32, u32, u32); 4] = [(320, 240, 1), (640, 480, 2), (1280, 720, 3), (1920, 1080, 4)];

pub fn bench_catalogue() -> Vec<BenchScene> {
    BENCH_STEPS
        .iter()
        .map(|&(width, height, density)| BenchScene {
            name: format!("objects_3d@{width}x{height}_d{density}"),
            level: Level::blob(),
            scene: scene3d::sized(0, width, height, density),
        })
        .collect()
}

pub fn find_bench(name: &str) -> Option<BenchScene> {
    bench_catalogue().into_iter().find(|s| s.name == name)
}

pub fn find(name: &str) -> Option<SceneSpec> {
    catalogue().into_iter().find(|s| s.name == name)
}
