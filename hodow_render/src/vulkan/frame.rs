//! A scene uploaded to a Vulkan device: images, buffers, pipelines and one command buffer that draws it, submitted again
//! for every frame.

use std::time::Instant;

use ash::vk;

use super::{COLOR_FORMAT, DEPTH_FORMAT, Session, failed, spirv};
use crate::image::Image;
use crate::scene::{Blend, Draw, Scene, Texture, unorm};
use crate::verify::{FrameTime, Prepared};

const FLOATS_PER_VERTEX: u32 = 10;
const FLOAT_BYTES: u32 = 4;
const TIMESTAMPS: u32 = 2;

struct DrawCall {
    vertices: vk::Buffer,
    indices: vk::Buffer,
    count: u32,
    pipeline: vk::Pipeline,
    set: Option<vk::DescriptorSet>,
}

pub struct Frame<'a> {
    session: &'a Session,
    width: u32,
    height: u32,
    buffers: Vec<(vk::Buffer, vk::DeviceMemory)>,
    images: Vec<(vk::Image, vk::DeviceMemory)>,
    views: Vec<vk::ImageView>,
    pipelines: Vec<vk::Pipeline>,
    framebuffer: vk::Framebuffer,
    descriptors: vk::DescriptorPool,
    queries: vk::QueryPool,
    command: vk::CommandBuffer,
    readback: Option<(vk::Buffer, vk::DeviceMemory)>,
    color: vk::Image,
}

impl Drop for Frame<'_> {
    fn drop(&mut self) {
        let d = &self.session.device;
        unsafe {
            let _ = d.device_wait_idle();
            if self.command != vk::CommandBuffer::null() {
                d.free_command_buffers(self.session.pool, &[self.command]);
            }
            d.destroy_query_pool(self.queries, None);
            d.destroy_descriptor_pool(self.descriptors, None);
            d.destroy_framebuffer(self.framebuffer, None);
            for &pipeline in &self.pipelines {
                d.destroy_pipeline(pipeline, None);
            }
            for &view in &self.views {
                d.destroy_image_view(view, None);
            }
            for &(image, memory) in &self.images {
                d.destroy_image(image, None);
                d.free_memory(memory, None);
            }
            for &(buffer, memory) in self.buffers.iter().chain(&self.readback) {
                d.destroy_buffer(buffer, None);
                d.free_memory(memory, None);
            }
        }
    }
}

impl<'a> Frame<'a> {
    pub fn new(session: &'a Session, scene: &Scene) -> Result<Self, String> {
        let mut frame = Self {
            session,
            width: scene.width,
            height: scene.height,
            buffers: Vec::new(),
            images: Vec::new(),
            views: Vec::new(),
            pipelines: Vec::new(),
            framebuffer: vk::Framebuffer::null(),
            descriptors: vk::DescriptorPool::null(),
            queries: vk::QueryPool::null(),
            command: vk::CommandBuffer::null(),
            readback: None,
            color: vk::Image::null(),
        };
        unsafe { frame.build(scene)? };
        Ok(frame)
    }

    unsafe fn build(&mut self, scene: &Scene) -> Result<(), String> {
        unsafe {
            let extent = vk::Extent3D {
                width: self.width,
                height: self.height,
                depth: 1,
            };
            let (color, color_view) = self.image(
                extent,
                COLOR_FORMAT,
                vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::TRANSFER_SRC,
                vk::ImageAspectFlags::COLOR,
            )?;
            self.color = color;
            let (_, depth_view) = self.image(
                extent,
                DEPTH_FORMAT,
                vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT,
                vk::ImageAspectFlags::DEPTH,
            )?;
            let attachments = [color_view, depth_view];
            self.framebuffer = self
                .session
                .device
                .create_framebuffer(
                    &vk::FramebufferCreateInfo::default()
                        .render_pass(self.session.render_pass)
                        .attachments(&attachments)
                        .width(self.width)
                        .height(self.height)
                        .layers(1),
                    None,
                )
                .map_err(failed("vkCreateFramebuffer"))?;
            let readback_bytes = u64::from(self.width) * u64::from(self.height) * 4;
            self.readback = Some(self.buffer(
                readback_bytes,
                vk::BufferUsageFlags::TRANSFER_DST,
                vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
                vk::MemoryPropertyFlags::HOST_CACHED,
            )?);
            let sets = self.textures(&scene.textures)?;
            let calls = self.draws(scene, &sets)?;
            if self.session.tick_ns.is_some() {
                self.queries = self
                    .session
                    .device
                    .create_query_pool(
                        &vk::QueryPoolCreateInfo::default()
                            .query_type(vk::QueryType::TIMESTAMP)
                            .query_count(TIMESTAMPS),
                        None,
                    )
                    .map_err(failed("vkCreateQueryPool"))?;
            }
            self.record(scene, &calls)
        }
    }

    unsafe fn image(
        &mut self,
        extent: vk::Extent3D,
        format: vk::Format,
        usage: vk::ImageUsageFlags,
        aspect: vk::ImageAspectFlags,
    ) -> Result<(vk::Image, vk::ImageView), String> {
        unsafe {
            let d = &self.session.device;
            let image = d
                .create_image(
                    &vk::ImageCreateInfo::default()
                        .image_type(vk::ImageType::TYPE_2D)
                        .format(format)
                        .extent(extent)
                        .mip_levels(1)
                        .array_layers(1)
                        .samples(vk::SampleCountFlags::TYPE_1)
                        .tiling(vk::ImageTiling::OPTIMAL)
                        .usage(usage)
                        .initial_layout(vk::ImageLayout::UNDEFINED),
                    None,
                )
                .map_err(failed("vkCreateImage"))?;
            let need = d.get_image_memory_requirements(image);
            let memory = self.allocate(
                need,
                vk::MemoryPropertyFlags::empty(),
                vk::MemoryPropertyFlags::DEVICE_LOCAL,
            );
            let Ok(memory) = memory else {
                d.destroy_image(image, None);
                return memory.map(|_| unreachable!());
            };
            self.images.push((image, memory));
            d.bind_image_memory(image, memory, 0)
                .map_err(failed("vkBindImageMemory"))?;
            let view = d
                .create_image_view(
                    &vk::ImageViewCreateInfo::default()
                        .image(image)
                        .view_type(vk::ImageViewType::TYPE_2D)
                        .format(format)
                        .subresource_range(subresource(aspect)),
                    None,
                )
                .map_err(failed("vkCreateImageView"))?;
            self.views.push(view);
            Ok((image, view))
        }
    }

    unsafe fn allocate(
        &self,
        need: vk::MemoryRequirements,
        required: vk::MemoryPropertyFlags,
        preferred: vk::MemoryPropertyFlags,
    ) -> Result<vk::DeviceMemory, String> {
        let index = self
            .session
            .memory_type(need.memory_type_bits, required, preferred)
            .ok_or("no suitable memory type")?;
        unsafe {
            self.session
                .device
                .allocate_memory(
                    &vk::MemoryAllocateInfo::default()
                        .allocation_size(need.size)
                        .memory_type_index(index),
                    None,
                )
                .map_err(failed("vkAllocateMemory"))
        }
    }

    unsafe fn buffer(
        &self,
        size: u64,
        usage: vk::BufferUsageFlags,
        required: vk::MemoryPropertyFlags,
        preferred: vk::MemoryPropertyFlags,
    ) -> Result<(vk::Buffer, vk::DeviceMemory), String> {
        unsafe {
            let d = &self.session.device;
            let buffer = d
                .create_buffer(&vk::BufferCreateInfo::default().size(size).usage(usage), None)
                .map_err(failed("vkCreateBuffer"))?;
            let bound = self
                .allocate(d.get_buffer_memory_requirements(buffer), required, preferred)
                .and_then(|memory| {
                    d.bind_buffer_memory(buffer, memory, 0)
                        .map(|()| memory)
                        .map_err(failed("vkBindBufferMemory"))
                });
            match bound {
                Ok(memory) => Ok((buffer, memory)),
                Err(e) => {
                    d.destroy_buffer(buffer, None);
                    Err(e)
                }
            }
        }
    }

    /// A host-visible buffer holding `bytes`, which the GPU then reads in place
    unsafe fn upload(&mut self, bytes: &[u8], usage: vk::BufferUsageFlags) -> Result<vk::Buffer, String> {
        unsafe {
            let (buffer, memory) = self.buffer(
                bytes.len() as u64,
                usage,
                vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
                vk::MemoryPropertyFlags::empty(),
            )?;
            self.buffers.push((buffer, memory));
            let d = &self.session.device;
            let ptr = d
                .map_memory(memory, 0, bytes.len() as u64, vk::MemoryMapFlags::empty())
                .map_err(failed("vkMapMemory"))?;
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr.cast::<u8>(), bytes.len());
            d.unmap_memory(memory);
            Ok(buffer)
        }
    }

    /// Uploads every texture and returns one descriptor set per texture
    unsafe fn textures(&mut self, textures: &[Texture]) -> Result<Vec<vk::DescriptorSet>, String> {
        if textures.is_empty() {
            return Ok(Vec::new());
        }
        unsafe {
            let count = textures.len() as u32;
            let sizes = [
                vk::DescriptorPoolSize::default()
                    .ty(vk::DescriptorType::SAMPLED_IMAGE)
                    .descriptor_count(count),
                vk::DescriptorPoolSize::default()
                    .ty(vk::DescriptorType::SAMPLER)
                    .descriptor_count(count),
            ];
            let d = &self.session.device;
            self.descriptors = d
                .create_descriptor_pool(
                    &vk::DescriptorPoolCreateInfo::default()
                        .max_sets(count)
                        .pool_sizes(&sizes),
                    None,
                )
                .map_err(failed("vkCreateDescriptorPool"))?;
            let layouts = vec![self.session.set_layout; textures.len()];
            let sets = d
                .allocate_descriptor_sets(
                    &vk::DescriptorSetAllocateInfo::default()
                        .descriptor_pool(self.descriptors)
                        .set_layouts(&layouts),
                )
                .map_err(failed("vkAllocateDescriptorSets"))?;
            for (texture, &set) in textures.iter().zip(&sets) {
                let view = self.upload_texture(texture)?;
                let image = [vk::DescriptorImageInfo::default()
                    .image_view(view)
                    .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
                let sampler = [vk::DescriptorImageInfo::default().sampler(self.session.sampler)];
                self.session.device.update_descriptor_sets(
                    &[
                        vk::WriteDescriptorSet::default()
                            .dst_set(set)
                            .dst_binding(0)
                            .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                            .image_info(&image),
                        vk::WriteDescriptorSet::default()
                            .dst_set(set)
                            .dst_binding(1)
                            .descriptor_type(vk::DescriptorType::SAMPLER)
                            .image_info(&sampler),
                    ],
                    &[],
                );
            }
            Ok(sets)
        }
    }

    unsafe fn upload_texture(&mut self, texture: &Texture) -> Result<vk::ImageView, String> {
        unsafe {
            let bytes: Vec<u8> = texture.texels.iter().flatten().copied().collect();
            let staging = self.upload(&bytes, vk::BufferUsageFlags::TRANSFER_SRC)?;
            let extent = vk::Extent3D {
                width: texture.width,
                height: texture.height,
                depth: 1,
            };
            let (image, view) = self.image(
                extent,
                COLOR_FORMAT,
                vk::ImageUsageFlags::SAMPLED | vk::ImageUsageFlags::TRANSFER_DST,
                vk::ImageAspectFlags::COLOR,
            )?;
            let d = &self.session.device;
            let cb = self.session.begin_one_time()?;
            let range = subresource(vk::ImageAspectFlags::COLOR);
            transition(
                d,
                cb,
                image,
                range,
                (vk::ImageLayout::UNDEFINED, vk::ImageLayout::TRANSFER_DST_OPTIMAL),
            );
            d.cmd_copy_buffer_to_image(
                cb,
                staging,
                image,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &[vk::BufferImageCopy::default()
                    .image_subresource(layers(vk::ImageAspectFlags::COLOR))
                    .image_extent(extent)],
            );
            transition(
                d,
                cb,
                image,
                range,
                (
                    vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                    vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                ),
            );
            self.session.end_and_submit(cb)?;
            Ok(view)
        }
    }

    unsafe fn draws(&mut self, scene: &Scene, sets: &[vk::DescriptorSet]) -> Result<Vec<DrawCall>, String> {
        let mut calls = Vec::new();
        for draw in scene.draws.iter().filter(|d| !d.indices.is_empty()) {
            unsafe {
                let floats: Vec<f32> = draw
                    .vertices
                    .iter()
                    .flat_map(|v| v.clip.into_iter().chain(v.color).chain(v.uv))
                    .collect();
                let vertices = self.upload(as_bytes(&floats), vk::BufferUsageFlags::VERTEX_BUFFER)?;
                let indices = self.upload(as_bytes(&draw.indices), vk::BufferUsageFlags::INDEX_BUFFER)?;
                let pipeline = self.pipeline(draw)?;
                self.pipelines.push(pipeline);
                calls.push(DrawCall {
                    vertices,
                    indices,
                    count: draw.indices.len() as u32,
                    pipeline,
                    set: draw.texture.map(|i| sets[i]),
                });
            }
        }
        Ok(calls)
    }

    unsafe fn pipeline(&self, draw: &Draw) -> Result<vk::Pipeline, String> {
        let fragment = if draw.texture.is_some() {
            spirv::FRAGMENT_TEXTURED
        } else {
            spirv::FRAGMENT_PLAIN
        };
        let stages = [
            vk::PipelineShaderStageCreateInfo::default()
                .stage(vk::ShaderStageFlags::VERTEX)
                .module(self.session.shaders)
                .name(spirv::VERTEX),
            vk::PipelineShaderStageCreateInfo::default()
                .stage(vk::ShaderStageFlags::FRAGMENT)
                .module(self.session.shaders)
                .name(fragment),
        ];
        let bindings = [vk::VertexInputBindingDescription::default()
            .binding(0)
            .stride(FLOATS_PER_VERTEX * FLOAT_BYTES)
            .input_rate(vk::VertexInputRate::VERTEX)];
        let attributes = [
            (0, vk::Format::R32G32B32A32_SFLOAT, 0),
            (1, vk::Format::R32G32B32A32_SFLOAT, 4),
            (2, vk::Format::R32G32_SFLOAT, 8),
        ]
        .map(|(location, format, floats)| {
            vk::VertexInputAttributeDescription::default()
                .location(location)
                .binding(0)
                .format(format)
                .offset(floats * FLOAT_BYTES)
        });
        let input = vk::PipelineVertexInputStateCreateInfo::default()
            .vertex_binding_descriptions(&bindings)
            .vertex_attribute_descriptions(&attributes);
        let assembly =
            vk::PipelineInputAssemblyStateCreateInfo::default().topology(vk::PrimitiveTopology::TRIANGLE_LIST);
        // A negative height puts clip Y up, as the reference and OpenGL have it
        let viewports = [vk::Viewport {
            x: 0.0,
            y: self.height as f32,
            width: self.width as f32,
            height: -(self.height as f32),
            min_depth: 0.0,
            max_depth: 1.0,
        }];
        let scissors = [vk::Rect2D {
            offset: vk::Offset2D { x: 0, y: 0 },
            extent: vk::Extent2D {
                width: self.width,
                height: self.height,
            },
        }];
        let viewport = vk::PipelineViewportStateCreateInfo::default()
            .viewports(&viewports)
            .scissors(&scissors);
        let raster = vk::PipelineRasterizationStateCreateInfo::default()
            .polygon_mode(vk::PolygonMode::FILL)
            .cull_mode(vk::CullModeFlags::NONE)
            .front_face(vk::FrontFace::CLOCKWISE)
            .line_width(1.0);
        let multisample =
            vk::PipelineMultisampleStateCreateInfo::default().rasterization_samples(vk::SampleCountFlags::TYPE_1);
        let depth = vk::PipelineDepthStencilStateCreateInfo::default()
            .depth_test_enable(draw.depth)
            .depth_write_enable(draw.depth)
            .depth_compare_op(vk::CompareOp::LESS);
        let blend_on = draw.blend == Blend::Alpha;
        let attachments = [vk::PipelineColorBlendAttachmentState::default()
            .blend_enable(blend_on)
            .src_color_blend_factor(vk::BlendFactor::SRC_ALPHA)
            .dst_color_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
            .color_blend_op(vk::BlendOp::ADD)
            .src_alpha_blend_factor(vk::BlendFactor::ONE)
            .dst_alpha_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
            .alpha_blend_op(vk::BlendOp::ADD)
            .color_write_mask(vk::ColorComponentFlags::RGBA)];
        let blend = vk::PipelineColorBlendStateCreateInfo::default().attachments(&attachments);
        let info = vk::GraphicsPipelineCreateInfo::default()
            .stages(&stages)
            .vertex_input_state(&input)
            .input_assembly_state(&assembly)
            .viewport_state(&viewport)
            .rasterization_state(&raster)
            .multisample_state(&multisample)
            .depth_stencil_state(&depth)
            .color_blend_state(&blend)
            .layout(self.session.layout)
            .render_pass(self.session.render_pass)
            .subpass(0);
        unsafe {
            self.session
                .device
                .create_graphics_pipelines(vk::PipelineCache::null(), &[info], None)
                .map_err(|(_, e)| format!("vkCreateGraphicsPipelines: {e}"))
                .map(|pipelines| pipelines[0])
        }
    }

    unsafe fn record(&mut self, scene: &Scene, calls: &[DrawCall]) -> Result<(), String> {
        unsafe {
            let d = &self.session.device;
            let cb = d
                .allocate_command_buffers(
                    &vk::CommandBufferAllocateInfo::default()
                        .command_pool(self.session.pool)
                        .level(vk::CommandBufferLevel::PRIMARY)
                        .command_buffer_count(1),
                )
                .map_err(failed("vkAllocateCommandBuffers"))?[0];
            self.command = cb;
            d.begin_command_buffer(cb, &vk::CommandBufferBeginInfo::default())
                .map_err(failed("vkBeginCommandBuffer"))?;
            let timed = self.queries != vk::QueryPool::null();
            if timed {
                d.cmd_reset_query_pool(cb, self.queries, 0, TIMESTAMPS);
                d.cmd_write_timestamp(cb, vk::PipelineStageFlags::TOP_OF_PIPE, self.queries, 0);
            }
            let clear = [
                vk::ClearValue {
                    color: vk::ClearColorValue {
                        float32: scene.clear.map(unorm),
                    },
                },
                vk::ClearValue {
                    depth_stencil: vk::ClearDepthStencilValue { depth: 1.0, stencil: 0 },
                },
            ];
            d.cmd_begin_render_pass(
                cb,
                &vk::RenderPassBeginInfo::default()
                    .render_pass(self.session.render_pass)
                    .framebuffer(self.framebuffer)
                    .render_area(vk::Rect2D {
                        offset: vk::Offset2D { x: 0, y: 0 },
                        extent: vk::Extent2D {
                            width: self.width,
                            height: self.height,
                        },
                    })
                    .clear_values(&clear),
                vk::SubpassContents::INLINE,
            );
            for call in calls {
                d.cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, call.pipeline);
                if let Some(set) = call.set {
                    d.cmd_bind_descriptor_sets(
                        cb,
                        vk::PipelineBindPoint::GRAPHICS,
                        self.session.layout,
                        0,
                        &[set],
                        &[],
                    );
                }
                d.cmd_bind_vertex_buffers(cb, 0, &[call.vertices], &[0]);
                d.cmd_bind_index_buffer(cb, call.indices, 0, vk::IndexType::UINT32);
                d.cmd_draw_indexed(cb, call.count, 1, 0, 0, 0);
            }
            d.cmd_end_render_pass(cb);
            if timed {
                d.cmd_write_timestamp(cb, vk::PipelineStageFlags::BOTTOM_OF_PIPE, self.queries, 1);
            }
            d.end_command_buffer(cb).map_err(failed("vkEndCommandBuffer"))
        }
    }

    fn gpu_time(&self) -> Option<std::time::Duration> {
        let tick_ns = self.session.tick_ns?;
        let mut stamps = [0_u64; TIMESTAMPS as usize];
        unsafe {
            self.session
                .device
                .get_query_pool_results(
                    self.queries,
                    0,
                    &mut stamps,
                    vk::QueryResultFlags::TYPE_64 | vk::QueryResultFlags::WAIT,
                )
                .ok()?;
        }
        let ticks = stamps[1].checked_sub(stamps[0])?;
        Some(std::time::Duration::from_secs_f64(ticks as f64 * tick_ns * 1e-9))
    }
}

impl Prepared for Frame<'_> {
    fn draw_frame(&mut self) -> Result<FrameTime, String> {
        let started = Instant::now();
        unsafe { self.session.submit(self.command)? };
        let cpu = started.elapsed();
        Ok(FrameTime {
            cpu,
            gpu: self.gpu_time(),
        })
    }

    fn read(&mut self) -> Result<Image, String> {
        let (buffer, memory) = self.readback.ok_or("no readback buffer")?;
        let bytes = self.width as usize * self.height as usize * 4;
        unsafe {
            let d = &self.session.device;
            let cb = self.session.begin_one_time()?;
            d.cmd_copy_image_to_buffer(
                cb,
                self.color,
                vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                buffer,
                &[vk::BufferImageCopy::default()
                    .image_subresource(layers(vk::ImageAspectFlags::COLOR))
                    .image_extent(vk::Extent3D {
                        width: self.width,
                        height: self.height,
                        depth: 1,
                    })],
            );
            self.session.end_and_submit(cb)?;
            let ptr = d
                .map_memory(memory, 0, bytes as u64, vk::MemoryMapFlags::empty())
                .map_err(failed("vkMapMemory"))?;
            let copy = std::slice::from_raw_parts(ptr.cast::<u8>(), bytes).to_vec();
            d.unmap_memory(memory);
            Image::from_rgba_bytes(self.width, self.height, &copy).ok_or_else(|| "read back has the wrong size".into())
        }
    }
}

fn subresource(aspect: vk::ImageAspectFlags) -> vk::ImageSubresourceRange {
    vk::ImageSubresourceRange::default()
        .aspect_mask(aspect)
        .level_count(1)
        .layer_count(1)
}

fn layers(aspect: vk::ImageAspectFlags) -> vk::ImageSubresourceLayers {
    vk::ImageSubresourceLayers::default().aspect_mask(aspect).layer_count(1)
}

unsafe fn transition(
    d: &ash::Device,
    cb: vk::CommandBuffer,
    image: vk::Image,
    range: vk::ImageSubresourceRange,
    (old, new): (vk::ImageLayout, vk::ImageLayout),
) {
    let (src_access, src_stage) = if old == vk::ImageLayout::UNDEFINED {
        (vk::AccessFlags::empty(), vk::PipelineStageFlags::TOP_OF_PIPE)
    } else {
        (vk::AccessFlags::TRANSFER_WRITE, vk::PipelineStageFlags::TRANSFER)
    };
    let (dst_access, dst_stage) = if new == vk::ImageLayout::TRANSFER_DST_OPTIMAL {
        (vk::AccessFlags::TRANSFER_WRITE, vk::PipelineStageFlags::TRANSFER)
    } else {
        (vk::AccessFlags::SHADER_READ, vk::PipelineStageFlags::FRAGMENT_SHADER)
    };
    unsafe {
        d.cmd_pipeline_barrier(
            cb,
            src_stage,
            dst_stage,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &[vk::ImageMemoryBarrier::default()
                .old_layout(old)
                .new_layout(new)
                .src_access_mask(src_access)
                .dst_access_mask(dst_access)
                .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .image(image)
                .subresource_range(range)],
        );
    }
}

fn as_bytes<T: Copy>(data: &[T]) -> &[u8] {
    // Plain `f32` and `u32` data: no padding, every bit pattern is a byte sequence
    unsafe { std::slice::from_raw_parts(data.as_ptr().cast(), std::mem::size_of_val(data)) }
}
