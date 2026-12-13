// SPDX-License-Identifier: Apache-2.0
//
// Derived from VK-GL-CTS:
//   external/vulkancts/modules/vulkan/device_generated_commands/vktDGCGraphicsMiscTestsExt.cpp
// Upstream revision: see hodow_cts/upstream/COMMIT
//
// Copyright (c) 2024 The Khronos Group Inc.
// Copyright (c) 2024 Valve Corporation.
// Licensed under the Apache License, Version 2.0 (see LICENSE at the repo root).
//
// Modifications: rewritten in Rust for hodow_cts. The programs are in `shaders/manifest/dgc_graphics_misc.toml` (case `dyn_vtx_input`,
// `scripts/gen_dgc_graphics_misc_manifest.py`). The monolithic `dynamic_vertex_input_monolithic[_execution_set]` cases and the
// shader object ones (`unlinked_spirv`) and the `fast_lib` / `optimized_lib` ones are here; the pipelines come from `build_draw_pipeline_with_input` of the
// draw tests with the vertex input and the binding strides as dynamic state, the shader objects are bound inside dynamic rendering. Vertex input binding divisors are 1 (the spec requires it for per-vertex rates; upstream uses 0).
//
// Check dynamic vertex input combined with DGC: 2x2 framebuffer, two executes with different vertex input states (one binding with two
// attributes for the top row, two bindings with separate attributes for the bottom row). With an execution set the frag shader of the second
// column reverses the colour components.

use vulkanalia::prelude::v1_0::*;
use vulkanalia::vk::{
    DeviceV1_3, ExtDeviceGeneratedCommandsExtensionDeviceCommands, ExtShaderObjectExtensionDeviceCommands,
};

use crate::generated::shaders::dgc_graphics_misc::ALL_SHARED_PROGRAM;
use crate::tcu::{TestError, TestOutcome, TestStatus};
use crate::vk::cmd_util::{
    begin_command_buffer, begin_render_pass, end_command_buffer, end_render_pass, make_rect_2d,
    submit_commands_and_wait,
};
use crate::vk::image_util::{make_image_memory_barrier, make_image_subresource_range};
use crate::vk::mem_util::{MemoryRequirement, flush_alloc};
use crate::vk::obj_util::{
    allocate_command_buffer, make_command_pool, make_framebuffer, make_pipeline_layout_with_push_constants,
    make_render_pass,
};
pub use crate::vk::programs::SharedProgram;
use crate::vk::programs::{BinaryCollection, create_shader_module};
use crate::vkt::tests::dgc::graphics_draw_tests::{
    Construction, DrawPipeline, ExtraState, PipelineOptions, StageModules, bind_shader_object_state,
    bind_shaders_with_nulls, build_draw_pipeline_with_input, copy_image_to_buffer, float_threshold_compare,
    make_address_buffer, push_back_element,
};
use crate::vkt::tests::dgc::util_ext::{
    DgcBuffer, DgcGenCmdsInfo, ExecutionSetManagerExt, IndirectCommandsLayoutBuilderExt, PreprocessBufferExt,
    check_dgc_ext_support,
};
use crate::vkt::tests::draw::util::ImageWithBuffer;
use crate::vkt::tests::shader_object::util::{ShaderObject, create_shader, shader_create_info};
use crate::vkt::{Context, TestCase, TestInstance};

type Vec4 = [f32; 4];

const FRAG_SHADER_COUNT: u32 = 2;

struct DynVtxCase {
    name: String,
    use_execution_set: bool,
    shader_objects: bool,
    construction: Construction,
}

impl TestCase for DynVtxCase {
    fn name(&self) -> &str {
        &self.name
    }

    /// `DynVtxInputCase::checkSupport`
    fn check_support(&self, context: &Context<'_>) -> Result<(), TestError> {
        let stage_flags = vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT;
        let bind_stages = if self.use_execution_set {
            stage_flags
        } else {
            vk::ShaderStageFlags::empty()
        };
        let (bind_stages_pipeline, bind_stages_shader_object) = if self.shader_objects {
            (vk::ShaderStageFlags::empty(), bind_stages)
        } else {
            (bind_stages, vk::ShaderStageFlags::empty())
        };
        check_dgc_ext_support(
            context,
            stage_flags,
            bind_stages_pipeline,
            bind_stages_shader_object,
            vk::IndirectCommandsInputModeFlagsEXT::empty(),
            false,
        )?;
        if self.construction != Construction::Monolithic {
            context.require_device_functionality("VK_EXT_graphics_pipeline_library")?;
        }
        if self.shader_objects {
            // With shader objects everything is dynamic.
            context.require_device_functionality("VK_EXT_shader_object")
        } else {
            context.require_device_functionality("VK_EXT_vertex_input_dynamic_state")
        }
    }

    fn programs(&self) -> BinaryCollection {
        ALL_SHARED_PROGRAM
            .iter()
            .find(|program| program.name == "dyn_vtx_input")
            .map_or(BinaryCollection::new(&[]), |program| program.programs)
    }

    fn create_instance<'a>(&'a self, context: &'a Context<'a>) -> Box<dyn TestInstance + 'a> {
        Box::new(DynVtxInstance {
            context,
            use_execution_set: self.use_execution_set,
            shader_objects: self.shader_objects,
            construction: self.construction,
        })
    }
}

struct DynVtxInstance<'a> {
    context: &'a Context<'a>,
    use_execution_set: bool,
    shader_objects: bool,
    construction: Construction,
}

/// A vertex of `PositionColor`: padding, position, padding, colour (16 bytes each).
fn position_color(position: Vec4, color: Vec4) -> [f32; 16] {
    let mut data = [0.0f32; 16];
    data[4..8].copy_from_slice(&position);
    data[12..16].copy_from_slice(&color);
    data
}

/// `SeparateColor`: padding, padding, colour.
fn separate_color(color: Vec4) -> [f32; 12] {
    let mut data = [0.0f32; 12];
    data[8..12].copy_from_slice(&color);
    data
}

/// `SeparatePosition`: four paddings, position.
fn separate_position(position: Vec4) -> [f32; 20] {
    let mut data = [0.0f32; 20];
    data[16..20].copy_from_slice(&position);
    data
}

impl TestInstance for DynVtxInstance<'_> {
    /// `DynVtxInputInstance::iterate`
    fn iterate(&mut self) -> TestOutcome {
        let context = self.context;
        let use_execution_set = self.use_execution_set;
        let shader_objects = self.shader_objects;
        let construction = self.construction;
        let device = context.get_device();
        let queue = context.get_universal_queue();
        let fb_extent = 2u32;
        let shader_stages = vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT;

        // Create data for the 4 quadrants. Each pixel is covered by 4 vertices forming a triangle strip.
        let vertices_per_pixel = 4u32;
        let red: Vec4 = [1.0, 0.0, 0.0, 1.0];
        let yellow: Vec4 = [1.0, 1.0, 0.0, 1.0];
        let magenta: Vec4 = [1.0, 0.0, 1.0, 1.0];
        let white: Vec4 = [1.0, 1.0, 1.0, 1.0];

        // This will be used for the top row.
        let top_row_data: Vec<[f32; 16]> = vec![
            position_color([-1.0, -1.0, 0.0, 1.0], red),
            position_color([-1.0, 0.0, 0.0, 1.0], red),
            position_color([0.0, -1.0, 0.0, 1.0], red),
            position_color([0.0, 0.0, 0.0, 1.0], red),
            position_color([0.0, -1.0, 0.0, 1.0], yellow),
            position_color([0.0, 0.0, 0.0, 1.0], yellow),
            position_color([1.0, -1.0, 0.0, 1.0], yellow),
            position_color([1.0, 0.0, 0.0, 1.0], yellow),
        ];

        // The bottom row uses two bindings, one with the colors and another one with the positions.
        let bottom_row_color: Vec<[f32; 12]> = vec![
            separate_color(magenta),
            separate_color(magenta),
            separate_color(magenta),
            separate_color(magenta),
            separate_color(white),
            separate_color(white),
            separate_color(white),
            separate_color(white),
        ];
        let bottom_row_position: Vec<[f32; 20]> = vec![
            separate_position([-1.0, 0.0, 0.0, 1.0]),
            separate_position([-1.0, 1.0, 0.0, 1.0]),
            separate_position([0.0, 0.0, 0.0, 1.0]),
            separate_position([0.0, 1.0, 0.0, 1.0]),
            separate_position([0.0, 0.0, 0.0, 1.0]),
            separate_position([0.0, 1.0, 0.0, 1.0]),
            separate_position([1.0, 0.0, 0.0, 1.0]),
            separate_position([1.0, 1.0, 0.0, 1.0]),
        ];

        let (_top_row_buffer, top_row_address) =
            make_address_buffer(context, &top_row_data, vk::BufferUsageFlags::VERTEX_BUFFER)?;
        let (_bottom_row_color_buffer, bottom_row_color_address) =
            make_address_buffer(context, &bottom_row_color, vk::BufferUsageFlags::VERTEX_BUFFER)?;
        let (_bottom_row_position_buffer, bottom_row_position_address) =
            make_address_buffer(context, &bottom_row_position, vk::BufferUsageFlags::VERTEX_BUFFER)?;

        let color_format = vk::Format::R8G8B8A8_UNORM;
        let color_usage = vk::ImageUsageFlags::COLOR_ATTACHMENT
            | vk::ImageUsageFlags::TRANSFER_SRC
            | vk::ImageUsageFlags::TRANSFER_DST;
        let color_buffer = ImageWithBuffer::new(context, fb_extent, fb_extent, color_format, color_usage, 4)?;

        let pipeline_layout = make_pipeline_layout_with_push_constants(device, &[], &[])?;

        let mut cmds_layout_builder = IndirectCommandsLayoutBuilderExt::new(
            vk::IndirectCommandsLayoutUsageFlagsEXT::empty(),
            shader_stages,
            *pipeline_layout,
        );
        if use_execution_set {
            cmds_layout_builder.add_execution_set_token(
                0,
                if shader_objects {
                    vk::IndirectExecutionSetInfoTypeEXT::SHADER_OBJECTS
                } else {
                    vk::IndirectExecutionSetInfoTypeEXT::PIPELINES
                },
                shader_stages,
            );
        }
        let offset = cmds_layout_builder.get_stream_range();
        cmds_layout_builder.add_vertex_buffer_token(offset, 0);
        let offset = cmds_layout_builder.get_stream_range();
        cmds_layout_builder.add_vertex_buffer_token(offset, 1);
        let offset = cmds_layout_builder.get_stream_range();
        cmds_layout_builder.add_draw_token(offset);
        let cmds_layout = cmds_layout_builder.build(device)?;

        let pipeline_count = if use_execution_set { 2u32 } else { 1 };
        debug_assert!(pipeline_count <= FRAG_SHADER_COUNT);

        let render_pass = make_render_pass(device, color_format)?;
        let framebuffer = make_framebuffer(device, *render_pass, &[*color_buffer.view], fb_extent, fb_extent, 1)?;

        let binaries = context.get_binary_collection();
        let vert_module = create_shader_module(device, binaries.get("vert")?)?;
        let mut frag_modules = Vec::new();
        for i in 0..pipeline_count {
            frag_modules.push(create_shader_module(device, binaries.get(&format!("frag{i}"))?)?);
        }

        let shader_flags = if use_execution_set {
            vk::ShaderCreateFlagsEXT::INDIRECT_BINDABLE
        } else {
            vk::ShaderCreateFlagsEXT::empty()
        };
        let make_shader_object = |stage: vk::ShaderStageFlags, name: &str| {
            let binary = binaries.get(name)?;
            let create_info = shader_create_info(
                shader_flags,
                stage,
                if stage == vk::ShaderStageFlags::VERTEX {
                    vk::ShaderStageFlags::FRAGMENT
                } else {
                    vk::ShaderStageFlags::empty()
                },
                vk::ShaderCodeTypeEXT::SPIRV,
                std::mem::size_of_val(binary.spirv),
                binary.spirv.as_ptr().cast(),
                &[],
                &[],
            );
            create_shader(device, &create_info)
        };
        let mut vert_shader_object: Option<ShaderObject<'_>> = None;
        let mut frag_shader_objects: Vec<ShaderObject<'_>> = Vec::new();
        if shader_objects {
            vert_shader_object = Some(make_shader_object(vk::ShaderStageFlags::VERTEX, "vert")?);
            for i in 0..pipeline_count {
                frag_shader_objects.push(make_shader_object(vk::ShaderStageFlags::FRAGMENT, &format!("frag{i}"))?);
            }
        }
        let vert_shader_handle = vert_shader_object
            .as_ref()
            .map_or(vk::ShaderEXT::null(), ShaderObject::get);

        let mut pipelines: Vec<DrawPipeline<'_>> = Vec::new();
        for frag_module in frag_modules.iter().filter(|_| !shader_objects) {
            pipelines.push(build_draw_pipeline_with_input(
                device,
                *pipeline_layout,
                *render_pass,
                &StageModules {
                    vert: *vert_module,
                    tesc: None,
                    tese: None,
                    geom: None,
                    frag: **frag_module,
                },
                &PipelineOptions {
                    extent: (fb_extent, fb_extent),
                    topology: vk::PrimitiveTopology::TRIANGLE_STRIP,
                    patch_control_points: 0,
                    dynamic_stride: true,
                    dynamic_patch_control_points: false,
                    no_vertex_input: true,
                    extra_attribute: false,
                    indirect_bindable: use_execution_set,
                    construction,
                    depth_test: false,
                    rendering: None,
                },
                None,
                ExtraState {
                    dynamic_vertex_input: true,
                    ..Default::default()
                },
            )?);
        }

        let mut ies_manager: Option<ExecutionSetManagerExt<'_>> = None;
        if use_execution_set {
            let mut manager = if shader_objects {
                let stage_infos = [
                    (vert_shader_handle, Vec::new()),
                    (frag_shader_objects[0].get(), Vec::new()),
                ];
                let mut manager = ExecutionSetManagerExt::new_shader(device, &stage_infos, &[], pipeline_count + 1)?;
                for (i, frag_shader) in frag_shader_objects.iter().enumerate() {
                    manager.add_shader(i as u32 + 1, frag_shader.get());
                }
                manager
            } else {
                let mut manager = ExecutionSetManagerExt::new_pipeline(device, *pipelines[0], pipeline_count)?;
                for (i, pipeline) in pipelines.iter().enumerate() {
                    manager.add_pipeline(i as u32, **pipeline);
                }
                manager
            };
            manager.update();
            ies_manager = Some(manager);
        }
        let ies_handle = ies_manager
            .as_ref()
            .map_or(vk::IndirectExecutionSetEXT::null(), ExecutionSetManagerExt::get);

        let sequence_count = fb_extent; // One draw per pixel in each row.

        let top_row_bindings = [
            vk::BindVertexBufferIndirectCommandEXT {
                buffer_address: top_row_address,
                size: std::mem::size_of_val(top_row_data.as_slice()) as u32,
                stride: std::mem::size_of::<[f32; 16]>() as u32,
            },
            vk::BindVertexBufferIndirectCommandEXT {
                buffer_address: 0,
                size: 0,
                stride: 0,
            },
        ];
        let bottom_row_bindings = [
            vk::BindVertexBufferIndirectCommandEXT {
                buffer_address: bottom_row_color_address,
                size: std::mem::size_of_val(bottom_row_color.as_slice()) as u32,
                stride: std::mem::size_of::<[f32; 12]>() as u32,
            },
            vk::BindVertexBufferIndirectCommandEXT {
                buffer_address: bottom_row_position_address,
                size: std::mem::size_of_val(bottom_row_position.as_slice()) as u32,
                stride: std::mem::size_of::<[f32; 20]>() as u32,
            },
        ];

        let mut row_data: Vec<Vec<u32>> = vec![Vec::new(), Vec::new()];
        for (data, bindings) in row_data.iter_mut().zip([&top_row_bindings, &bottom_row_bindings]) {
            for i in 0..sequence_count {
                if use_execution_set {
                    if shader_objects {
                        data.push(0); // Vert shader index.
                        data.push(i + 1); // Frag shader index.
                    } else {
                        data.push(i);
                    }
                }
                for binding_cmd in bindings {
                    push_back_element(data, binding_cmd);
                }
                let draw_cmd = vk::DrawIndirectCommand {
                    vertex_count: vertices_per_pixel,
                    instance_count: 1,
                    first_vertex: vertices_per_pixel * i,
                    first_instance: 0,
                };
                push_back_element(data, &draw_cmd);
            }
        }

        let mut dgc_buffers = Vec::new();
        for data in &row_data {
            let size = std::mem::size_of_val(data.as_slice()) as vk::DeviceSize;
            let buffer = DgcBuffer::new(
                context,
                size,
                vk::BufferUsageFlags::empty(),
                MemoryRequirement::HOST_VISIBLE,
            )?;
            {
                let alloc = buffer.get_allocation();
                // SAFETY: the buffer was created with the size of the data.
                unsafe {
                    std::ptr::copy_nonoverlapping(data.as_ptr().cast::<u8>(), alloc.get_host_ptr(), size as usize);
                };
                flush_alloc(device, alloc)?;
            }
            dgc_buffers.push(buffer);
        }

        let preprocess_pipeline = if !use_execution_set && !shader_objects {
            *pipelines[0]
        } else {
            vk::Pipeline::null()
        };
        let preprocess_shaders: Vec<vk::ShaderEXT> = if !use_execution_set && shader_objects {
            vec![vert_shader_handle, frag_shader_objects[0].get()]
        } else {
            Vec::new()
        };
        let mut preprocess_buffers = Vec::new();
        for _ in 0..2 {
            preprocess_buffers.push(PreprocessBufferExt::new_with_shaders(
                context,
                ies_handle,
                cmds_layout.get(),
                sequence_count,
                0,
                preprocess_pipeline,
                &preprocess_shaders,
                0,
            )?);
        }

        let cmd_pool = make_command_pool(device, context.get_universal_queue_family_index())?;
        let cmd_buffer_owner = allocate_command_buffer(device, *cmd_pool, vk::CommandBufferLevel::PRIMARY)?;
        let cmd_buffer = cmd_buffer_owner.get();

        begin_command_buffer(device, cmd_buffer)?;
        let render_area = make_rect_2d(0, 0, fb_extent, fb_extent);
        let clear_value = vk::ClearValue {
            color: vk::ClearColorValue {
                float32: [0.0, 0.0, 0.0, 1.0],
            },
        };
        if shader_objects {
            let to_attachment = make_image_memory_barrier(
                vk::AccessFlags::empty(),
                vk::AccessFlags::COLOR_ATTACHMENT_READ | vk::AccessFlags::COLOR_ATTACHMENT_WRITE,
                vk::ImageLayout::UNDEFINED,
                vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
                color_buffer.image.get(),
                make_image_subresource_range(vk::ImageAspectFlags::COLOR, 0, 1, 0, 1),
            );
            let color_attachment = [vk::RenderingAttachmentInfo::builder()
                .image_view(*color_buffer.view)
                .image_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
                .resolve_mode(vk::ResolveModeFlags::NONE)
                .load_op(vk::AttachmentLoadOp::CLEAR)
                .store_op(vk::AttachmentStoreOp::STORE)
                .clear_value(clear_value)
                .build()];
            let rendering_info = vk::RenderingInfo::builder()
                .render_area(render_area)
                .layer_count(1)
                .view_mask(0)
                .color_attachments(&color_attachment);
            unsafe {
                device.cmd_pipeline_barrier(
                    cmd_buffer,
                    vk::PipelineStageFlags::TOP_OF_PIPE,
                    vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
                    vk::DependencyFlags::empty(),
                    &[] as &[vk::MemoryBarrier],
                    &[] as &[vk::BufferMemoryBarrier],
                    &[to_attachment],
                );
                device.cmd_begin_rendering(cmd_buffer, &rendering_info);
            }
        } else {
            begin_render_pass(device, cmd_buffer, *render_pass, *framebuffer, render_area, clear_value);
        }

        let binding_descriptions = [
            vk::VertexInputBindingDescription2EXT {
                binding: 0,
                stride: 0,
                input_rate: vk::VertexInputRate::VERTEX,
                divisor: 1,
                ..Default::default()
            },
            vk::VertexInputBindingDescription2EXT {
                binding: 1,
                stride: 0,
                input_rate: vk::VertexInputRate::VERTEX,
                divisor: 1,
                ..Default::default()
            },
        ];
        let attribute = |location: u32, binding: u32, offset: u32| vk::VertexInputAttributeDescription2EXT {
            location,
            binding,
            format: vk::Format::R32G32B32A32_SFLOAT,
            offset,
            ..Default::default()
        };

        let bind_point = vk::PipelineBindPoint::GRAPHICS;
        let execute_row = |row: usize, attributes: &[vk::VertexInputAttributeDescription2EXT]| {
            unsafe { device.cmd_set_vertex_input_ext(cmd_buffer, &binding_descriptions, attributes) };
            let cmds_info = if shader_objects {
                DgcGenCmdsInfo::new_with_shaders(
                    shader_stages,
                    ies_handle,
                    cmds_layout.get(),
                    dgc_buffers[row].get_device_address(),
                    dgc_buffers[row].get_size(),
                    preprocess_buffers[row].get_device_address(),
                    preprocess_buffers[row].get_size(),
                    sequence_count,
                    0,
                    0,
                    &preprocess_shaders,
                )
            } else {
                DgcGenCmdsInfo::new(
                    shader_stages,
                    ies_handle,
                    cmds_layout.get(),
                    dgc_buffers[row].get_device_address(),
                    dgc_buffers[row].get_size(),
                    preprocess_buffers[row].get_device_address(),
                    preprocess_buffers[row].get_size(),
                    sequence_count,
                    0,
                    0,
                    preprocess_pipeline,
                )
            };
            unsafe { device.cmd_execute_generated_commands_ext(cmd_buffer, false, cmds_info.get()) };
        };

        // `GraphicsPipelineWrapper::bind`: a pipeline, or a vertex and fragment shader pair with every other state set dynamically.
        let bind_pipeline = |index: usize| {
            if shader_objects {
                bind_shaders_with_nulls(
                    context,
                    cmd_buffer,
                    &[
                        (vk::ShaderStageFlags::VERTEX, vert_shader_handle),
                        (vk::ShaderStageFlags::FRAGMENT, frag_shader_objects[index].get()),
                    ],
                );
                bind_shader_object_state(
                    context,
                    cmd_buffer,
                    vk::PrimitiveTopology::TRIANGLE_STRIP,
                    0,
                    (fb_extent, fb_extent),
                    None,
                );
            } else {
                unsafe { device.cmd_bind_pipeline(cmd_buffer, bind_point, *pipelines[index]) };
            }
        };

        bind_pipeline(0);
        execute_row(0, &[attribute(0, 0, 16), attribute(1, 0, 48)]);

        bind_pipeline(pipeline_count as usize - 1);
        execute_row(1, &[attribute(0, 1, 64), attribute(1, 0, 32)]);

        if shader_objects {
            unsafe { device.cmd_end_rendering(cmd_buffer) };
        } else {
            end_render_pass(device, cmd_buffer);
        }
        copy_image_to_buffer(
            device,
            cmd_buffer,
            color_buffer.image.get(),
            color_buffer.buffer.get(),
            fb_extent,
            fb_extent,
            1,
        );
        end_command_buffer(device, cmd_buffer)?;
        submit_commands_and_wait(device, queue, cmd_buffer)?;

        let result = color_buffer.read_bytes(device)?;
        let mut reference: Vec<Vec4> = Vec::new();
        for y in 0..fb_extent {
            for x in 0..fb_extent {
                let mut color: Vec4 = [1.0, x as f32, y as f32, 1.0];
                if use_execution_set && x > 0 {
                    // The frag shader used in col 1 reverses component order (frag1).
                    color = [color[3], color[2], color[1], color[0]];
                }
                reference.push(color);
            }
        }
        if !float_threshold_compare(result, &reference, [0.0; 4]) {
            return Ok(TestStatus::fail(
                "Unexpected result in color buffer; check log for details",
            ));
        }
        Ok(TestStatus::pass("Pass"))
    }
}

/// The `dynamic_vertex_input_*` cases, by their full dotted path in `dgc`.
pub fn create_dgc_graphics_misc_dyn_vtx_tests_ext() -> Vec<(String, Box<dyn TestCase>)> {
    let mut cases: Vec<(String, Box<dyn TestCase>)> = Vec::new();
    for (suffix, shader_objects, construction) in [
        ("monolithic", false, Construction::Monolithic),
        ("fast_lib", false, Construction::FastLinked),
        ("optimized_lib", false, Construction::LinkTimeOptimized),
        ("unlinked_spirv", true, Construction::Monolithic),
    ] {
        for use_execution_set in [false, true] {
            let name = format!(
                "dynamic_vertex_input_{suffix}{}",
                if use_execution_set { "_execution_set" } else { "" }
            );
            cases.push((
                format!("ext.graphics.misc.{name}"),
                Box::new(DynVtxCase {
                    name,
                    use_execution_set,
                    shader_objects,
                    construction,
                }) as Box<dyn TestCase>,
            ));
        }
    }
    cases
}
