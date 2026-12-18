//! Small helpers for scenes laid out in pixels.

use crate::image::Rgba8;
use crate::scene::{Vertex, color_of};

pub const WIDTH: u32 = 256;
pub const HEIGHT: u32 = 256;

pub fn to_clip(x: f32, y: f32, width: u32, height: u32) -> [f32; 2] {
    [x / width as f32 * 2.0 - 1.0, 1.0 - y / height as f32 * 2.0]
}

/// Four vertices of the pixel rectangle `x0..x1`, `y0..y1`, at depth `z` (-1 near, 1 far), with the same colour and uv 0..1
pub fn rect(
    width: u32,
    height: u32,
    (x0, y0, x1, y1): (f32, f32, f32, f32),
    z: f32,
    color: [f32; 4],
) -> (Vec<Vertex>, Vec<u32>) {
    let corner = |x: f32, y: f32, u: f32, v: f32| {
        let [cx, cy] = to_clip(x, y, width, height);
        Vertex {
            clip: [cx, cy, z, 1.0],
            color,
            uv: [u, v],
        }
    };
    (
        vec![
            corner(x0, y0, 0.0, 0.0),
            corner(x1, y0, 1.0, 0.0),
            corner(x1, y1, 1.0, 1.0),
            corner(x0, y1, 0.0, 1.0),
        ],
        vec![0, 1, 2, 0, 2, 3],
    )
}

pub fn opaque(rgb: [u8; 3]) -> [f32; 4] {
    color_of([rgb[0], rgb[1], rgb[2], 255])
}

/// A colour that is a different one for every id (and never the black or the white of a clear)
pub fn id_color(id: u32) -> Rgba8 {
    let h = id.wrapping_mul(0x9E37_79B1).rotate_left(13).wrapping_mul(0x85EB_CA6B);
    [
        (h & 0xFF) as u8 | 0x10,
        ((h >> 8) & 0xFF) as u8 | 0x10,
        ((h >> 16) & 0xFF) as u8 | 0x10,
        255,
    ]
}
