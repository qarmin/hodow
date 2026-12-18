//! The vertex and fragment shaders of every scene, written once in WGSL; each backend translates them with naga.
//!
//! `vs_main` is for OpenGL (clip depth in -1..1), `vs_vulkan` maps it to the 0..1 of Vulkan and Direct3D.

pub const WGSL: &str = "
struct Varyings {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) uv: vec2<f32>,
};

@vertex
fn vs_main(@location(0) clip: vec4<f32>, @location(1) color: vec4<f32>, @location(2) uv: vec2<f32>) -> Varyings {
    return Varyings(clip, color, uv);
}

@vertex
fn vs_vulkan(@location(0) clip: vec4<f32>, @location(1) color: vec4<f32>, @location(2) uv: vec2<f32>) -> Varyings {
    return Varyings(vec4<f32>(clip.x, clip.y, (clip.z + clip.w) * 0.5, clip.w), color, uv);
}

@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var image_sampler: sampler;

@fragment
fn fs_plain(@location(0) color: vec4<f32>, @location(1) uv: vec2<f32>) -> @location(0) vec4<f32> {
    return color;
}

@fragment
fn fs_textured(@location(0) color: vec4<f32>, @location(1) uv: vec2<f32>) -> @location(0) vec4<f32> {
    return color * textureSample(image, image_sampler, uv);
}
";
