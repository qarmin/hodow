//! The shared WGSL shaders as one SPIR-V module holding every entry point.

use crate::shaders::WGSL;

pub const VERTEX: &std::ffi::CStr = c"vs_vulkan";
pub const FRAGMENT_PLAIN: &std::ffi::CStr = c"fs_plain";
pub const FRAGMENT_TEXTURED: &std::ffi::CStr = c"fs_textured";

pub fn module() -> Result<Vec<u32>, String> {
    let module = naga::front::wgsl::parse_str(WGSL).map_err(|e| e.emit_to_string(WGSL))?;
    let info = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::empty())
        .validate(&module)
        .map_err(|e| format!("WGSL: {e}"))?;
    // No coordinate adjustment: the pipelines flip Y with a negative viewport and the vertex shader maps depth itself
    let options = naga::back::spv::Options {
        lang_version: (1, 0),
        flags: naga::back::spv::WriterFlags::empty(),
        ..Default::default()
    };
    naga::back::spv::write_vec(&module, &info, &options, None).map_err(|e| format!("SPIR-V: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const STACK_BYTES: usize = 64 * 1024 * 1024;
    const SPIRV_MAGIC: u32 = 0x0723_0203;

    #[test]
    fn the_shaders_translate_to_spirv() {
        // naga recurses deeply in an unoptimised build
        let words = std::thread::Builder::new()
            .stack_size(STACK_BYTES)
            .spawn(module)
            .unwrap()
            .join()
            .unwrap()
            .unwrap();
        assert_eq!(words[0], SPIRV_MAGIC);
    }
}
