use std::ffi::CString;

use super::shaders::Glsl;
use crate::scene::Texture;

pub struct Program {
    pub id: u32,
    pub sampler_location: Option<i32>,
}

type GetIv = unsafe fn(u32, u32, *mut i32);
type GetLog = unsafe fn(u32, i32, *mut i32, *mut gl::types::GLchar);

unsafe fn info_log(object: u32, get_iv: GetIv, get_log: GetLog) -> String {
    unsafe {
        let mut len = 0;
        get_iv(object, gl::INFO_LOG_LENGTH, &mut len);
        let mut buf = vec![0_u8; len.max(1) as usize];
        get_log(object, len, std::ptr::null_mut(), buf.as_mut_ptr().cast());
        let text = String::from_utf8_lossy(&buf).trim_end_matches('\0').trim().to_string();
        text.lines().take(6).collect::<Vec<_>>().join(" / ")
    }
}

unsafe fn compile(kind: u32, source: &str) -> Result<u32, String> {
    unsafe {
        let shader = gl::CreateShader(kind);
        let ptr = source.as_ptr().cast();
        let len = source.len() as i32;
        gl::ShaderSource(shader, 1, &ptr, &len);
        gl::CompileShader(shader);
        let mut ok = 0;
        gl::GetShaderiv(shader, gl::COMPILE_STATUS, &mut ok);
        if ok == 0 {
            let log = info_log(shader, gl::GetShaderiv, gl::GetShaderInfoLog);
            gl::DeleteShader(shader);
            return Err(format!("shader did not compile: {log}"));
        }
        Ok(shader)
    }
}

impl Program {
    pub fn build(vertex: &Glsl, fragment: &Glsl) -> Result<Self, String> {
        unsafe {
            let vs = compile(gl::VERTEX_SHADER, &vertex.source)?;
            let fs = compile(gl::FRAGMENT_SHADER, &fragment.source)?;
            let id = gl::CreateProgram();
            gl::AttachShader(id, vs);
            gl::AttachShader(id, fs);
            gl::LinkProgram(id);
            gl::DeleteShader(vs);
            gl::DeleteShader(fs);
            let mut ok = 0;
            gl::GetProgramiv(id, gl::LINK_STATUS, &mut ok);
            if ok == 0 {
                let log = info_log(id, gl::GetProgramiv, gl::GetProgramInfoLog);
                gl::DeleteProgram(id);
                return Err(format!("program did not link: {log}"));
            }
            let sampler_location = fragment.sampler_uniform.as_ref().and_then(|name| {
                let name = CString::new(name.as_str()).ok()?;
                let location = gl::GetUniformLocation(id, name.as_ptr());
                (location >= 0).then_some(location)
            });
            Ok(Self { id, sampler_location })
        }
    }
}

pub fn upload_texture(texture: &Texture) -> Result<u32, String> {
    let bytes: Vec<u8> = texture.texels.iter().flatten().copied().collect();
    let mut name = 0;
    unsafe {
        gl::GenTextures(1, &mut name);
        gl::BindTexture(gl::TEXTURE_2D, name);
        gl::PixelStorei(gl::UNPACK_ALIGNMENT, 1);
        gl::TexImage2D(
            gl::TEXTURE_2D,
            0,
            gl::RGBA8 as i32,
            texture.width as i32,
            texture.height as i32,
            0,
            gl::RGBA,
            gl::UNSIGNED_BYTE,
            bytes.as_ptr().cast(),
        );
        for (parameter, value) in [
            (gl::TEXTURE_MIN_FILTER, gl::NEAREST),
            (gl::TEXTURE_MAG_FILTER, gl::NEAREST),
            (gl::TEXTURE_WRAP_S, gl::CLAMP_TO_EDGE),
            (gl::TEXTURE_WRAP_T, gl::CLAMP_TO_EDGE),
        ] {
            gl::TexParameteri(gl::TEXTURE_2D, parameter, value as i32);
        }
        match gl::GetError() {
            gl::NO_ERROR => Ok(name),
            code => Err(format!("texture upload: GL error {code:#06x}")),
        }
    }
}
