//! Solid objects turning in front of a camera: perspective, interpolation, depth where they intersect, texturing and shading
//! all at once. Judged by the size of the largest area that is wrong, because a healthy driver differs from the reference
//! at edges and in the last bit of a colour, a broken one in large black areas, stretched polygons or foreign textures.

use super::SceneSpec;
use super::mesh::{self, Instance, MeshVertex};
use crate::diff::Level;
use crate::image::Rgba8;
use crate::scene::{Scene, Texture};

const WIDTH: u32 = 320;
const HEIGHT: u32 = 240;
const CLEAR: Rgba8 = [20, 24, 40, 255];
const FRAMES: u32 = 120;
const TURN_PER_FRAME: f32 = 0.05;
const LIGHT: [f32; 3] = [0.4, 0.7, 0.6];
const CHECKER_SIZE: u32 = 32;
const CHECKER_CELL: u32 = 4;

pub fn specs() -> Vec<SceneSpec> {
    vec![SceneSpec {
        name: "objects_3d",
        level: Level::blob(),
        frames: FRAMES,
        build: objects,
    }]
}

fn checker() -> Texture {
    let texels = (0..CHECKER_SIZE * CHECKER_SIZE)
        .map(|i| {
            let (x, y) = (i % CHECKER_SIZE / CHECKER_CELL, i / CHECKER_SIZE / CHECKER_CELL);
            if (x + y) % 2 == 0 {
                [235, 235, 235, 255]
            } else {
                [40 + (x * 12) as u8, 90, 200 - (y * 12) as u8, 255]
            }
        })
        .collect();
    Texture {
        width: CHECKER_SIZE,
        height: CHECKER_SIZE,
        texels,
    }
}

fn normalize(v: [f32; 3]) -> [f32; 3] {
    let length = v.iter().map(|c| c * c).sum::<f32>().sqrt();
    v.map(|c| c / length)
}

fn objects(frame: u32) -> Scene {
    sized(frame, WIDTH, HEIGHT, 1)
}

/// The same scene at another resolution, with `density` times as many segments around every round object
pub fn sized(frame: u32, width: u32, height: u32, density: u32) -> Scene {
    let angle = frame as f32 * TURN_PER_FRAME;
    let projection = mesh::perspective(1.0, width as f32 / height as f32, 0.5, 30.0);
    let view = mesh::mul(mesh::translate(0.0, 0.0, -7.0), mesh::rotate_x(0.35));
    let view_projection = mesh::mul(projection, view);
    let light = normalize(LIGHT);
    let mut scene = Scene::new(width, height, CLEAR);
    scene.textures.push(checker());

    let white = |_: &MeshVertex| [1.0, 1.0, 1.0];
    let by_latitude = |v: &MeshVertex| {
        [
            0.5 + 0.5 * v.normal[1],
            0.9 - 0.5 * v.normal[1],
            0.3 + 0.4 * v.normal[0],
        ]
    };
    let orange = |_: &MeshVertex| [0.95, 0.55, 0.1];
    let spin = |speed: f32| mesh::mul(mesh::rotate_y(angle * speed), mesh::rotate_x(angle * speed * 0.7));
    let place = |x: f32, y: f32, speed: f32| mesh::mul(mesh::translate(x, y, 0.0), spin(speed));

    let objects = [
        (
            mesh::cube(1.0),
            place(-2.6, 0.0, 1.0),
            Some(0),
            &white as &dyn Fn(&MeshVertex) -> [f32; 3],
        ),
        (
            mesh::sphere(1.3, 32 * density, 20 * density),
            place(0.0, 0.0, 0.5),
            None,
            &by_latitude,
        ),
        (mesh::cube(0.7), place(0.4, 0.5, -1.3), Some(0), &white),
        (
            mesh::torus(1.0, 0.4, 32 * density, 16 * density),
            place(2.8, 0.0, 0.8),
            None,
            &orange,
        ),
    ];
    for (mesh, model, texture, color) in &objects {
        scene.draws.push(mesh::instantiate(
            mesh,
            &Instance {
                model: *model,
                view_projection,
                light,
                texture: *texture,
                color,
            },
        ));
    }
    scene
}
