//! What a frame is made of, in terms every backend and the reference rasterizer can draw the same way.
//!
//! Vertices are already in clip space and carry a finished colour: the transforms and the lighting of a scene are done on
//! the CPU, so what the graphics API is tested for is rasterization, interpolation, texturing, depth and blending, and a
//! difference cannot come from vertex arithmetic.

use crate::image::Rgba8;

#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    pub clip: [f32; 4],
    pub color: [f32; 4],
    pub uv: [f32; 2],
}

#[derive(Clone, Debug)]
pub struct Texture {
    pub width: u32,
    pub height: u32,
    pub texels: Vec<Rgba8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blend {
    Off,
    /// `SRC_ALPHA, ONE_MINUS_SRC_ALPHA` for colour, `ONE, ONE_MINUS_SRC_ALPHA` for alpha
    Alpha,
}

#[derive(Clone, Debug)]
pub struct Draw {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    /// Index into [`Scene::textures`]; the fragment colour is the interpolated colour times the nearest texel
    pub texture: Option<usize>,
    /// Depth test `LESS` with depth writes, against a buffer cleared to 1.0
    pub depth: bool,
    pub blend: Blend,
}

#[derive(Clone, Debug)]
pub struct Scene {
    pub width: u32,
    pub height: u32,
    pub clear: Rgba8,
    pub textures: Vec<Texture>,
    pub draws: Vec<Draw>,
}

impl Scene {
    pub fn new(width: u32, height: u32, clear: Rgba8) -> Self {
        Self {
            width,
            height,
            clear,
            textures: Vec::new(),
            draws: Vec::new(),
        }
    }
}

pub fn unorm(value: u8) -> f32 {
    f32::from(value) / 255.0
}

pub fn color_of(rgba: Rgba8) -> [f32; 4] {
    rgba.map(unorm)
}
