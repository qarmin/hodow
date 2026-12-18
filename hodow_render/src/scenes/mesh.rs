//! Procedural meshes and the little matrix maths the 3D scene needs, all in f32 and column-major.

use std::f32::consts::{PI, TAU};

use crate::scene::{Blend, Draw, Vertex};

pub type Mat4 = [[f32; 4]; 4];

pub fn identity() -> Mat4 {
    [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

pub fn mul(a: Mat4, b: Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for (c, column) in out.iter_mut().enumerate() {
        for (r, cell) in column.iter_mut().enumerate() {
            *cell = (0..4).map(|k| a[k][r] * b[c][k]).sum();
        }
    }
    out
}

pub fn translate(x: f32, y: f32, z: f32) -> Mat4 {
    let mut m = identity();
    m[3] = [x, y, z, 1.0];
    m
}

pub fn rotate_y(angle: f32) -> Mat4 {
    let (s, c) = angle.sin_cos();
    let mut m = identity();
    m[0] = [c, 0.0, -s, 0.0];
    m[2] = [s, 0.0, c, 0.0];
    m
}

pub fn rotate_x(angle: f32) -> Mat4 {
    let (s, c) = angle.sin_cos();
    let mut m = identity();
    m[1] = [0.0, c, s, 0.0];
    m[2] = [0.0, -s, c, 0.0];
    m
}

/// OpenGL clip space: z from -1 at the near plane to 1 at the far one
pub fn perspective(fov_y: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
    let f = 1.0 / (fov_y / 2.0).tan();
    let mut m = [[0.0; 4]; 4];
    m[0][0] = f / aspect;
    m[1][1] = f;
    m[2][2] = (far + near) / (near - far);
    m[2][3] = -1.0;
    m[3][2] = 2.0 * far * near / (near - far);
    m
}

pub fn transform(m: Mat4, p: [f32; 4]) -> [f32; 4] {
    [0, 1, 2, 3].map(|r| (0..4).map(|k| m[k][r] * p[k]).sum())
}

#[derive(Clone, Copy)]
pub struct MeshVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
}

pub struct Mesh {
    pub vertices: Vec<MeshVertex>,
    pub indices: Vec<u32>,
}

pub fn cube(half: f32) -> Mesh {
    let faces: [([f32; 3], [f32; 3], [f32; 3]); 6] = [
        ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ([0.0, 0.0, -1.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ([1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]),
        ([-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
        ([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
        ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
    ];
    let mut mesh = Mesh {
        vertices: Vec::new(),
        indices: Vec::new(),
    };
    for (normal, right, up) in faces {
        let base = mesh.vertices.len() as u32;
        for (u, v) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
            let (a, b) = (u * 2.0 - 1.0, 1.0 - v * 2.0);
            let position = [0, 1, 2].map(|i| (normal[i] + right[i] * a + up[i] * b) * half);
            mesh.vertices.push(MeshVertex {
                position,
                normal,
                uv: [u, v],
            });
        }
        mesh.indices.extend([0, 1, 2, 0, 2, 3].map(|i| base + i));
    }
    mesh
}

/// A grid over two angles; `point(u, v)` gives the position and the normal for `u`, `v` in 0..1
fn parametric(columns: u32, rows: u32, point: impl Fn(f32, f32) -> ([f32; 3], [f32; 3])) -> Mesh {
    let mut mesh = Mesh {
        vertices: Vec::new(),
        indices: Vec::new(),
    };
    for row in 0..=rows {
        for column in 0..=columns {
            let (u, v) = (column as f32 / columns as f32, row as f32 / rows as f32);
            let (position, normal) = point(u, v);
            mesh.vertices.push(MeshVertex {
                position,
                normal,
                uv: [u, v],
            });
        }
    }
    let stride = columns + 1;
    for row in 0..rows {
        for column in 0..columns {
            let i = row * stride + column;
            mesh.indices
                .extend([i, i + 1, i + stride + 1, i, i + stride + 1, i + stride]);
        }
    }
    mesh
}

pub fn sphere(radius: f32, columns: u32, rows: u32) -> Mesh {
    parametric(columns, rows, |u, v| {
        let (theta, phi) = (v * PI, u * TAU);
        let n = [theta.sin() * phi.cos(), theta.cos(), theta.sin() * phi.sin()];
        (n.map(|c| c * radius), n)
    })
}

pub fn torus(major: f32, minor: f32, columns: u32, rows: u32) -> Mesh {
    parametric(columns, rows, |u, v| {
        let (a, b) = (u * TAU, v * TAU);
        let n = [b.cos() * a.cos(), b.sin(), b.cos() * a.sin()];
        let position = [
            (major + minor * b.cos()) * a.cos(),
            minor * b.sin(),
            (major + minor * b.cos()) * a.sin(),
        ];
        (position, n)
    })
}

pub struct Instance<'a> {
    pub model: Mat4,
    pub view_projection: Mat4,
    pub light: [f32; 3],
    pub texture: Option<usize>,
    pub color: &'a dyn Fn(&MeshVertex) -> [f32; 3],
}

/// The mesh in clip space with a Lambert term baked into every vertex colour
pub fn instantiate(mesh: &Mesh, instance: &Instance) -> Draw {
    let mvp = mul(instance.view_projection, instance.model);
    let vertices = mesh
        .vertices
        .iter()
        .map(|v| {
            let [x, y, z, _] = transform(instance.model, [v.normal[0], v.normal[1], v.normal[2], 0.0]);
            let lambert = (x * instance.light[0] + y * instance.light[1] + z * instance.light[2]).max(0.0);
            let shade = 0.25 + 0.75 * lambert;
            let base = (instance.color)(v);
            let [px, py, pz] = v.position;
            Vertex {
                clip: transform(mvp, [px, py, pz, 1.0]),
                color: [base[0] * shade, base[1] * shade, base[2] * shade, 1.0],
                uv: v.uv,
            }
        })
        .collect();
    Draw {
        vertices,
        indices: mesh.indices.clone(),
        texture: instance.texture,
        depth: true,
        blend: Blend::Off,
    }
}
