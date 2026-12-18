//! The vertex and fragment shaders of every scene, written once in WGSL and translated to GLSL ES 3.00 by naga.

use naga::back::glsl;

use crate::shaders::WGSL;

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
    let module = naga::front::wgsl::parse_str(WGSL).map_err(|e| e.emit_to_string(WGSL))?;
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
