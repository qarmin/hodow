//! Scenes whose result is unambiguous: pixel-aligned rectangles, nearest sampling at texel centres, flat colours.

use super::SceneSpec;
use super::build::{HEIGHT, WIDTH, id_color, opaque, rect};
use crate::diff::Level;
use crate::image::Rgba8;
use crate::scene::{Blend, Draw, Scene, Texture, Vertex, color_of};

const CLEAR: Rgba8 = [16, 16, 24, 255];
const WHITE: [f32; 4] = [1.0; 4];

pub fn specs() -> Vec<SceneSpec> {
    let still = |name, level, build: fn(u32) -> Scene| SceneSpec {
        name,
        level,
        frames: 1,
        build,
    };
    vec![
        still("clear_only", Level::Exact, clear_only),
        still("quad_grid", Level::Exact, quad_grid),
        still("texel_identity", Level::Exact, texel_identity),
        still("depth_order", Level::Exact, depth_order),
        still("blend_alpha", Level::Exact, blend_alpha),
        still("outside_viewport", Level::Exact, outside_viewport),
        still("gradient", Level::Approximate, gradient),
    ]
}

fn draw(vertices: Vec<Vertex>, indices: Vec<u32>) -> Draw {
    Draw {
        vertices,
        indices,
        texture: None,
        depth: false,
        blend: Blend::Off,
    }
}

fn rect_draw(rectangle: (f32, f32, f32, f32), z: f32, color: [f32; 4]) -> Draw {
    let (vertices, indices) = rect(WIDTH, HEIGHT, rectangle, z, color);
    draw(vertices, indices)
}

fn clear_only(_: u32) -> Scene {
    Scene::new(WIDTH, HEIGHT, [32, 64, 96, 255])
}

/// 16 x 16 cells, each its own colour, all in one indexed draw: a vertex or an index lost anywhere is a wrong cell
fn quad_grid(_: u32) -> Scene {
    const CELLS: u32 = 16;
    let size = (WIDTH / CELLS) as f32;
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for id in 0..CELLS * CELLS {
        let (x, y) = ((id % CELLS) as f32 * size, (id / CELLS) as f32 * size);
        let (v, i) = rect(WIDTH, HEIGHT, (x, y, x + size, y + size), 0.0, color_of(id_color(id)));
        let base = vertices.len() as u32;
        vertices.extend(v);
        indices.extend(i.into_iter().map(|i| base + i));
    }
    let mut scene = Scene::new(WIDTH, HEIGHT, CLEAR);
    scene.draws.push(draw(vertices, indices));
    scene
}

fn unique_texture(size: u32) -> Texture {
    let step = 255 / size.max(1);
    let texels = (0..size * size)
        .map(|i| {
            let (x, y) = (i % size, i / size);
            [(x * step) as u8, (y * step) as u8, ((x * 3 + y * 5) % 256) as u8, 255]
        })
        .collect();
    Texture {
        width: size,
        height: size,
        texels,
    }
}

/// Every texel of a texture has its own colour; shown 1:1, magnified 2x and 5x, so each texel is a known block of pixels
fn texel_identity(_: u32) -> Scene {
    let mut scene = Scene::new(WIDTH, HEIGHT, CLEAR);
    scene.textures = vec![unique_texture(64), unique_texture(16)];
    for (texture, rectangle) in [
        (0, (8.0, 8.0, 72.0, 72.0)),
        (0, (80.0, 8.0, 208.0, 136.0)),
        (1, (8.0, 140.0, 88.0, 220.0)),
    ] {
        let mut d = rect_draw(rectangle, 0.0, WHITE);
        d.texture = Some(texture);
        scene.draws.push(d);
    }
    scene
}

/// Left: three overlapping quads drawn out of order with the depth test; right: the same without, where the last drawn wins
fn depth_order(_: u32) -> Scene {
    let mut scene = Scene::new(WIDTH, HEIGHT, CLEAR);
    for (x, depth) in [(0.0, true), (128.0, false)] {
        let quads = [
            ((x + 20.0, 60.0, x + 100.0, 200.0), 0.5, [60, 60, 230]),
            ((x + 10.0, 20.0, x + 80.0, 120.0), -0.5, [230, 40, 40]),
            ((x + 40.0, 90.0, x + 120.0, 230.0), 0.0, [40, 200, 60]),
        ];
        for (rectangle, z, rgb) in quads {
            let mut d = rect_draw(rectangle, z, opaque(rgb));
            d.depth = depth;
            scene.draws.push(d);
        }
    }
    scene
}

fn blend_alpha(_: u32) -> Scene {
    let mut scene = Scene::new(WIDTH, HEIGHT, CLEAR);
    scene
        .draws
        .push(rect_draw((16.0, 16.0, 240.0, 240.0), 0.0, opaque([200, 200, 40])));
    for (rectangle, rgb, alpha) in [
        ((32.0, 32.0, 160.0, 160.0), [220, 30, 30], 64),
        ((96.0, 64.0, 224.0, 192.0), [30, 30, 220], 128),
        ((64.0, 128.0, 192.0, 224.0), [30, 220, 30], 192),
    ] {
        let mut d = rect_draw(rectangle, 0.0, color_of([rgb[0], rgb[1], rgb[2], alpha]));
        d.blend = Blend::Alpha;
        scene.draws.push(d);
    }
    scene
}

/// Nothing may show for the rectangle beyond the frame, the one that straddles an edge is cut, a huge triangle covers it all
fn outside_viewport(_: u32) -> Scene {
    let mut scene = Scene::new(WIDTH, HEIGHT, CLEAR);
    scene
        .draws
        .push(rect_draw((300.0, 20.0, 420.0, 140.0), 0.0, opaque([255, 0, 0])));
    scene
        .draws
        .push(rect_draw((-60.0, 150.0, 40.0, 250.0), 0.0, opaque([0, 255, 0])));
    scene
        .draws
        .push(rect_draw((200.0, -50.0, 300.0, 40.0), 0.0, opaque([0, 0, 255])));
    let huge = |x: f32, y: f32| Vertex {
        clip: [x, y, 0.5, 1.0],
        color: opaque([90, 90, 90]),
        uv: [0.0, 0.0],
    };
    let mut d = draw(
        vec![huge(-20.0, -20.0), huge(20.0, -20.0), huge(0.0, 20.0)],
        vec![0, 1, 2],
    );
    d.depth = true;
    scene.draws.insert(0, d);
    scene
}

fn gradient(_: u32) -> Scene {
    let mut scene = Scene::new(WIDTH, HEIGHT, CLEAR);
    let (mut vertices, indices) = rect(WIDTH, HEIGHT, (16.0, 16.0, 240.0, 240.0), 0.0, WHITE);
    for (vertex, rgb) in vertices
        .iter_mut()
        .zip([[255, 0, 0], [0, 255, 0], [0, 0, 255], [255, 255, 0]])
    {
        vertex.color = opaque(rgb);
    }
    scene.draws.push(draw(vertices, indices));
    scene
}
