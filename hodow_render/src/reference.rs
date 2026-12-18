//! The CPU reference: draws a [`Scene`] the way a conforming rasterizer does, on a 1/256 pixel grid with the top-left fill
//! rule, perspective-correct interpolation, `LESS` depth, nearest texturing and 8-bit blending.
//!
//! A triangle with a vertex at or behind the eye (`w <= 0`) is skipped: scenes keep their geometry in front of the camera
//! because clipping is not what this reference is for.

use crate::image::{Image, Rgba8};
use crate::scene::{Blend, Draw, Scene, Texture, Vertex, unorm};

const SUBPIXEL: f64 = 256.0;
const MIN_W: f32 = 1e-6;

#[derive(Clone, Copy)]
struct Projected {
    x: f64,
    y: f64,
    depth: f64,
    inv_w: f64,
    vertex: Vertex,
}

pub fn render(scene: &Scene) -> Image {
    let mut image = Image::new(scene.width, scene.height, scene.clear);
    let mut depth = vec![1.0_f32; image.pixels.len()];
    for draw in &scene.draws {
        for triangle in draw.indices.chunks_exact(3) {
            let corners = [triangle[0], triangle[1], triangle[2]]
                .map(|i| project(draw.vertices[i as usize], scene.width, scene.height));
            if let [Some(a), Some(b), Some(c)] = corners {
                fill(&mut image, &mut depth, scene, draw, [a, b, c]);
            }
        }
    }
    image
}

fn snap(value: f64) -> f64 {
    (value * SUBPIXEL).round() / SUBPIXEL
}

fn project(vertex: Vertex, width: u32, height: u32) -> Option<Projected> {
    let [x, y, z, w] = vertex.clip;
    if w <= MIN_W {
        return None;
    }
    let (x, y, z, w) = (f64::from(x), f64::from(y), f64::from(z), f64::from(w));
    Some(Projected {
        x: snap((x / w * 0.5 + 0.5) * f64::from(width)),
        y: snap((1.0 - (y / w * 0.5 + 0.5)) * f64::from(height)),
        depth: z / w * 0.5 + 0.5,
        inv_w: 1.0 / w,
        vertex,
    })
}

/// Positive on the inner side of `a -> b` for a triangle that is clockwise on a screen with y down
fn edge(a: (f64, f64), b: (f64, f64), p: (f64, f64)) -> f64 {
    (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)
}

fn owns_edge_pixels(a: (f64, f64), b: (f64, f64)) -> bool {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    (dy == 0.0 && dx > 0.0) || dy < 0.0
}

fn fill(image: &mut Image, depth: &mut [f32], scene: &Scene, draw: &Draw, mut t: [Projected; 3]) {
    let point = |p: &Projected| (p.x, p.y);
    let mut area = edge(point(&t[0]), point(&t[1]), point(&t[2]));
    if area == 0.0 {
        return;
    }
    if area < 0.0 {
        t.swap(1, 2);
        area = -area;
    }
    let [a, b, c] = [point(&t[0]), point(&t[1]), point(&t[2])];
    let min_x = a.0.min(b.0).min(c.0).floor().max(0.0) as u32;
    let min_y = a.1.min(b.1).min(c.1).floor().max(0.0) as u32;
    let max_x = (a.0.max(b.0).max(c.0).ceil().min(f64::from(image.width)) as u32).min(image.width);
    let max_y = (a.1.max(b.1).max(c.1).ceil().min(f64::from(image.height)) as u32).min(image.height);
    let owns = [owns_edge_pixels(b, c), owns_edge_pixels(c, a), owns_edge_pixels(a, b)];
    let texture = draw.texture.map(|i| &scene.textures[i]);
    for y in min_y..max_y {
        for x in min_x..max_x {
            let p = (f64::from(x) + 0.5, f64::from(y) + 0.5);
            let w = [edge(b, c, p), edge(c, a, p), edge(a, b, p)];
            if w.iter().zip(owns).any(|(&w, owns)| w < 0.0 || (w == 0.0 && !owns)) {
                continue;
            }
            let l = w.map(|w| w / area);
            let z = l[0] * t[0].depth + l[1] * t[1].depth + l[2] * t[2].depth;
            let index = image.index(x, y);
            if draw.depth {
                if z as f32 >= depth[index] {
                    continue;
                }
                depth[index] = z as f32;
            }
            let source = shade(&t, l, texture);
            let destination = image.pixels[index];
            image.pixels[index] = blend(draw.blend, source, destination);
        }
    }
}

fn shade(t: &[Projected; 3], l: [f64; 3], texture: Option<&Texture>) -> [f32; 4] {
    let weights = [l[0] * t[0].inv_w, l[1] * t[1].inv_w, l[2] * t[2].inv_w];
    let sum = weights[0] + weights[1] + weights[2];
    let mix = |pick: &dyn Fn(&Vertex) -> f32| {
        ((weights[0] * f64::from(pick(&t[0].vertex))
            + weights[1] * f64::from(pick(&t[1].vertex))
            + weights[2] * f64::from(pick(&t[2].vertex)))
            / sum) as f32
    };
    let mut color = [0, 1, 2, 3].map(|i| mix(&|v| v.color[i]));
    if let Some(texture) = texture {
        let texel = sample_nearest(texture, mix(&|v| v.uv[0]), mix(&|v| v.uv[1]));
        for (channel, texel) in color.iter_mut().zip(texel) {
            *channel *= unorm(texel);
        }
    }
    color
}

fn sample_nearest(texture: &Texture, u: f32, v: f32) -> Rgba8 {
    let texel = |coordinate: f32, size: u32| ((coordinate * size as f32).floor().max(0.0) as u32).min(size - 1);
    texture.texels[(texel(v, texture.height) * texture.width + texel(u, texture.width)) as usize]
}

fn to_unorm(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0 + 0.5).floor() as u8
}

fn blend(mode: Blend, source: [f32; 4], destination: Rgba8) -> Rgba8 {
    match mode {
        Blend::Off => source.map(to_unorm),
        Blend::Alpha => {
            let dst = destination.map(unorm);
            let a = source[3];
            [
                source[0] * a + dst[0] * (1.0 - a),
                source[1] * a + dst[1] * (1.0 - a),
                source[2] * a + dst[2] * (1.0 - a),
                a + dst[3] * (1.0 - a),
            ]
            .map(to_unorm)
        }
    }
}
