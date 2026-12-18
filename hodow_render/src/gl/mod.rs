//! OpenGL ES 3.0 on the headless EGL context of `hodow_gpu`: a scene is drawn into a framebuffer object and read back.

mod program;
mod shaders;

use hodow_gpu::opengl::burn::gl_string;
use hodow_gpu::opengl::{GlApiHint, GpuOptions, OpenGLMode, init_opengl};

use crate::image::Image;
use crate::scene::{Blend, Draw, Scene};

const FLOATS_PER_VERTEX: usize = 10;
const GLES_MAJOR: u8 = 3;
const GLES_MINOR: u8 = 0;

pub struct Session {
    _context: OpenGLMode,
    pub label: String,
    plain: program::Program,
    textured: program::Program,
}

fn check(what: &str) -> Result<(), String> {
    match unsafe { gl::GetError() } {
        gl::NO_ERROR => Ok(()),
        code => Err(format!("{what}: GL error {code:#06x}")),
    }
}

impl crate::verify::Backend for Session {
    fn label(&self) -> String {
        self.label.clone()
    }

    fn render(&self, scene: &Scene) -> Result<Image, String> {
        Session::render(self, scene)
    }
}

impl Session {
    pub fn open() -> Result<Self, String> {
        let options = GpuOptions {
            no_window: true,
            gl_api: GlApiHint::Gles {
                major: GLES_MAJOR,
                minor: GLES_MINOR,
            },
            ..Default::default()
        };
        let context = init_opengl(&options).map_err(|e| format!("no OpenGL ES context: {e}"))?;
        let label = unsafe { format!("{} - {}", gl_string(gl::VERSION), gl_string(gl::RENDERER)) };
        let translated = shaders::translate_all()?;
        let plain = program::Program::build(&translated.vertex, &translated.plain)?;
        let textured = program::Program::build(&translated.vertex, &translated.textured)?;
        Ok(Self {
            _context: context,
            label,
            plain,
            textured,
        })
    }

    pub fn render(&self, scene: &Scene) -> Result<Image, String> {
        let target = Target::new(scene.width, scene.height)?;
        unsafe {
            gl::Viewport(0, 0, scene.width as i32, scene.height as i32);
            gl::Disable(gl::SCISSOR_TEST);
            gl::Disable(gl::CULL_FACE);
            gl::DepthMask(gl::TRUE);
            gl::ColorMask(gl::TRUE, gl::TRUE, gl::TRUE, gl::TRUE);
            let [r, g, b, a] = scene.clear.map(crate::scene::unorm);
            gl::ClearColor(r, g, b, a);
            gl::ClearDepthf(1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);
        }
        let textures = scene
            .textures
            .iter()
            .map(program::upload_texture)
            .collect::<Result<Vec<_>, _>>()?;
        for draw in &scene.draws {
            let program = if draw.texture.is_some() {
                &self.textured
            } else {
                &self.plain
            };
            let texture = draw.texture.map(|i| textures[i]);
            draw_one(program, draw, texture)?;
        }
        let image = target.read(scene.width, scene.height)?;
        unsafe { gl::DeleteTextures(textures.len() as i32, textures.as_ptr()) };
        check("frame")?;
        Ok(image)
    }
}

fn draw_one(program: &program::Program, draw: &Draw, texture: Option<u32>) -> Result<(), String> {
    let data: Vec<f32> = draw
        .vertices
        .iter()
        .flat_map(|v| v.clip.into_iter().chain(v.color).chain(v.uv))
        .collect();
    unsafe {
        let (mut vao, mut buffers) = (0, [0_u32; 2]);
        gl::GenVertexArrays(1, &mut vao);
        gl::BindVertexArray(vao);
        gl::GenBuffers(2, buffers.as_mut_ptr());
        gl::BindBuffer(gl::ARRAY_BUFFER, buffers[0]);
        gl::BufferData(
            gl::ARRAY_BUFFER,
            std::mem::size_of_val(data.as_slice()) as isize,
            data.as_ptr().cast(),
            gl::STATIC_DRAW,
        );
        gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, buffers[1]);
        gl::BufferData(
            gl::ELEMENT_ARRAY_BUFFER,
            std::mem::size_of_val(draw.indices.as_slice()) as isize,
            draw.indices.as_ptr().cast(),
            gl::STATIC_DRAW,
        );
        let stride = (FLOATS_PER_VERTEX * 4) as i32;
        for (location, components, offset) in [(0_u32, 4, 0), (1, 4, 4), (2, 2, 8)] {
            gl::EnableVertexAttribArray(location);
            gl::VertexAttribPointer(
                location,
                components,
                gl::FLOAT,
                gl::FALSE,
                stride,
                (offset * 4) as *const _,
            );
        }
        gl::UseProgram(program.id);
        if let (Some(texture), Some(location)) = (texture, program.sampler_location) {
            gl::ActiveTexture(gl::TEXTURE0);
            gl::BindTexture(gl::TEXTURE_2D, texture);
            gl::Uniform1i(location, 0);
        }
        if draw.depth {
            gl::Enable(gl::DEPTH_TEST);
            gl::DepthFunc(gl::LESS);
        } else {
            gl::Disable(gl::DEPTH_TEST);
        }
        match draw.blend {
            Blend::Off => gl::Disable(gl::BLEND),
            Blend::Alpha => {
                gl::Enable(gl::BLEND);
                gl::BlendFuncSeparate(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA, gl::ONE, gl::ONE_MINUS_SRC_ALPHA);
                gl::BlendEquation(gl::FUNC_ADD);
            }
        }
        gl::DrawElements(
            gl::TRIANGLES,
            draw.indices.len() as i32,
            gl::UNSIGNED_INT,
            std::ptr::null(),
        );
        gl::DeleteBuffers(2, buffers.as_ptr());
        gl::DeleteVertexArrays(1, &vao);
    }
    check("draw")
}

/// The colour and depth attachments a frame is drawn into
struct Target {
    framebuffer: u32,
    renderbuffers: [u32; 2],
}

impl Target {
    fn new(width: u32, height: u32) -> Result<Self, String> {
        unsafe {
            let (mut framebuffer, mut renderbuffers) = (0, [0_u32; 2]);
            gl::GenFramebuffers(1, &mut framebuffer);
            gl::GenRenderbuffers(2, renderbuffers.as_mut_ptr());
            gl::BindFramebuffer(gl::FRAMEBUFFER, framebuffer);
            for (renderbuffer, format, attachment) in [
                (renderbuffers[0], gl::RGBA8, gl::COLOR_ATTACHMENT0),
                (renderbuffers[1], gl::DEPTH_COMPONENT24, gl::DEPTH_ATTACHMENT),
            ] {
                gl::BindRenderbuffer(gl::RENDERBUFFER, renderbuffer);
                gl::RenderbufferStorage(gl::RENDERBUFFER, format, width as i32, height as i32);
                gl::FramebufferRenderbuffer(gl::FRAMEBUFFER, attachment, gl::RENDERBUFFER, renderbuffer);
            }
            let target = Self {
                framebuffer,
                renderbuffers,
            };
            match gl::CheckFramebufferStatus(gl::FRAMEBUFFER) {
                gl::FRAMEBUFFER_COMPLETE => Ok(target),
                status => Err(format!("framebuffer incomplete: {status:#06x}")),
            }
        }
    }

    fn read(&self, width: u32, height: u32) -> Result<Image, String> {
        let mut bytes = vec![0_u8; width as usize * height as usize * 4];
        unsafe {
            gl::PixelStorei(gl::PACK_ALIGNMENT, 1);
            gl::ReadPixels(
                0,
                0,
                width as i32,
                height as i32,
                gl::RGBA,
                gl::UNSIGNED_BYTE,
                bytes.as_mut_ptr().cast(),
            );
        }
        check("read back")?;
        let bottom_up = Image::from_rgba_bytes(width, height, &bytes).ok_or("read back has the wrong size")?;
        Ok(bottom_up.flipped_vertically())
    }
}

impl Drop for Target {
    fn drop(&mut self) {
        unsafe {
            gl::BindFramebuffer(gl::FRAMEBUFFER, 0);
            gl::DeleteRenderbuffers(2, self.renderbuffers.as_ptr());
            gl::DeleteFramebuffers(1, &self.framebuffer);
        }
    }
}
