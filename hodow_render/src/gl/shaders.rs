//! The vertex and fragment shaders of every scene, written once in WGSL and translated to GLSL ES 3.00 by naga.

use naga::back::glsl;

const SOURCE: &str = "
struct Varyings {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) uv: vec2<f32>,
};

@vertex
fn vs_main(@location(0) clip: vec4<f32>, @location(1) color: vec4<f32>, @location(2) uv: vec2<f32>) -> Varyings {
    return Varyings(clip, color, uv);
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

const GLES_VERSION: u16 = 300;

pub struct Glsl {
    pub source: String,
    /// The sampler uniform's name, when the stage samples a texture
    pub sampler_uniform: Option<String>,
}

pub struct Translated {
    pub vertex: Glsl,
    pub plain: Glsl,
    pub textured: Glsl,
}

fn translate(stage: naga::ShaderStage, entry: &str) -> Result<Glsl, String> {
    let module = naga::front::wgsl::parse_str(SOURCE).map_err(|e| e.emit_to_string(SOURCE))?;
    let info = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
        .validate(&module)
        .map_err(|e| format!("WGSL: {e}"))?;
    let options = glsl::Options {
        version: glsl::Version::new_gles(GLES_VERSION),
        writer_flags: glsl::WriterFlags::empty(),
        ..Default::default()
    };
    let pipeline = glsl::PipelineOptions {
        shader_stage: stage,
        entry_point: entry.into(),
        multiview: None,
    };
    let mut source = String::new();
    let reflection = glsl::Writer::new(
        &mut source,
        &module,
        &info,
        &options,
        &pipeline,
        naga::proc::BoundsCheckPolicies::default(),
    )
    .and_then(|mut writer| writer.write())
    .map_err(|e| format!("GLSL for {entry}: {e}"))?;
    Ok(Glsl {
        source,
        sampler_uniform: reflection.texture_mapping.keys().next().cloned(),
    })
}

pub fn translate_all() -> Result<Translated, String> {
    Ok(Translated {
        vertex: translate(naga::ShaderStage::Vertex, "vs_main")?,
        plain: translate(naga::ShaderStage::Fragment, "fs_plain")?,
        textured: translate(naga::ShaderStage::Fragment, "fs_textured")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const STACK_BYTES: usize = 64 * 1024 * 1024;

    #[test]
    fn the_shaders_translate_to_glsl_es() {
        // naga recurses deeply in an unoptimised build
        let translated = std::thread::Builder::new()
            .stack_size(STACK_BYTES)
            .spawn(translate_all)
            .unwrap()
            .join()
            .unwrap()
            .unwrap();
        assert!(translated.vertex.source.contains("#version 300 es"));
        assert!(translated.textured.sampler_uniform.is_some());
        assert!(translated.plain.sampler_uniform.is_none());
    }
}
