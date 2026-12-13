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
// Modifications: rewritten in Rust for hodow_cts. The programs are in `shaders/manifest/dgc_graphics_misc.toml` (cases `reuse_es` and
// `reuse_noes`, `scripts/gen_dgc_graphics_misc_manifest.py`). The pipelines are made by `build_draw_pipeline` of the draw tests, so only the
// monolithic, fast linked and link time optimized constructions exist; the `unlinked_spirv` ones (shader objects) bind the shaders and the
// states by hand inside dynamic rendering.
//
// Here: `reuse_dgc_for_normal_*` of `dgc.ext.graphics.misc` (NormalDGCDrawReuseInstance): normal draws and DGC draws sharing a pipeline
// (or the pipelines of an execution set) in both orders.

use vulkanalia::prelude::v1_0::*;
use vulkanalia::vk::{DeviceV1_3, ExtDeviceGeneratedCommandsExtensionDeviceCommands};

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
use crate::vk::pipeline_construction::{PipelineConstructionType, check_pipeline_construction_requirements};
pub use crate::vk::programs::SharedProgram;
use crate::vk::programs::{BinaryCollection, create_shader_module};
use crate::vkt::tests::dgc::graphics_draw_tests::{
    Construction, PipelineOptions, StageModules, bind_shader_object_state, bind_shaders_with_nulls,
    build_draw_pipeline, copy_image_to_buffer, float_threshold_compare, make_address_buffer, push_back_element,
};
use crate::vkt::tests::dgc::util_ext::{
    DgcBuffer, DgcGenCmdsInfo, ExecutionSetManagerExt, IndirectCommandsLayoutBuilderExt, PreprocessBufferExt,
    check_dgc_ext_support,
};
use crate::vkt::tests::draw::util::ImageWithBuffer;
use crate::vkt::tests::shader_object::util::{ShaderObject, create_shader, shader_create_info};
use crate::vkt::{Context, TestCase, TestInstance};

type Vec4 = [f32; 4];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Order {
    NormalDgc,
    DgcNormal,
}

#[derive(Clone, Copy)]
struct Params {
    construction: Construction,
    /// The `unlinked_spirv` construction type: `construction` is then not used.
    shader_objects: bool,
    order: Order,
    use_execution_set: bool,
}

impl Params {
    /// This will also determine the number of frag shaders in use.
    fn frag_colors(&self) -> Vec<Vec4> {
        if self.use_execution_set {
            vec![[1.0, 0.0, 0.0, 1.0], [1.0, 1.0, 0.0, 1.0], [1.0, 1.0, 1.0, 1.0]]
        } else {
            vec![[1.0, 0.0, 1.0, 1.0]]
        }
    }

    fn construction_type(&self) -> PipelineConstructionType {
        match self.construction {
            Construction::Monolithic => PipelineConstructionType::Monolithic,
            Construction::FastLinked => PipelineConstructionType::FastLinkedLibrary,
            Construction::LinkTimeOptimized => PipelineConstructionType::LinkTimeOptimizedLibrary,
        }
    }
}

struct ReuseCase {
    name: String,
    params: Params,
}

impl TestCase for ReuseCase {
    fn name(&self) -> &str {
        &self.name
    }

    /// `NormalDGCDrawReuseCase::checkSupport`
    fn check_support(&self, context: &Context<'_>) -> Result<(), TestError> {
        let stage_flags = vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT;
        let bind_stages = if self.params.use_execution_set {
            stage_flags
        } else {
            vk::ShaderStageFlags::empty()
        };
        let (bind_stages_pipeline, bind_stages_shader_object) = if self.params.shader_objects {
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
        if self.params.shader_objects {
            context.require_device_functionality("VK_EXT_shader_object")?;
        } else if self.params.construction != Construction::Monolithic {
            context.require_device_functionality("VK_EXT_graphics_pipeline_library")?;
            check_pipeline_construction_requirements(context, self.params.construction_type())?;
        }
        Ok(())
    }

    fn programs(&self) -> BinaryCollection {
        let wanted = if self.params.use_execution_set {
            "reuse_es"
        } else {
            "reuse_noes"
        };
        ALL_SHARED_PROGRAM
            .iter()
            .find(|program| program.name == wanted)
            .map_or(BinaryCollection::new(&[]), |program| program.programs)
    }

    fn create_instance<'a>(&'a self, context: &'a Context<'a>) -> Box<dyn TestInstance + 'a> {
        Box::new(ReuseInstance {
            context,
            params: self.params,
        })
    }
}

struct ReuseInstance<'a> {
    context: &'a Context<'a>,
    params: Params,
}

impl TestInstance for ReuseInstance<'_> {
    /// `NormalDGCDrawReuseInstance::iterate`
    fn iterate(&mut self) -> TestOutcome {
        let context = self.context;
        let params = self.params;
        let device = context.get_device();
        let queue = context.get_universal_queue();
        let fb_extent = 2u32;
        let color_format = vk::Format::R8G8B8A8_UNORM;
        let color_usage = vk::ImageUsageFlags::COLOR_ATTACHMENT
            | vk::ImageUsageFlags::TRANSFER_SRC
            | vk::ImageUsageFlags::TRANSFER_DST;
        let stage_flags = vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT;
        let frag_colors = params.frag_colors();
        let pipeline_count = frag_colors.len() as u32;

        let color_buffer = ImageWithBuffer::new(context, fb_extent, fb_extent, color_format, color_usage, 4)?;
        let render_pass = make_render_pass(device, color_format)?;
        let framebuffer = make_framebuffer(device, *render_pass, &[*color_buffer.view], fb_extent, fb_extent, 1)?;

        // Shaders.
        let binaries = context.get_binary_collection();
        let vert_module = create_shader_module(device, binaries.get("vert")?)?;
        let mut frag_modules = Vec::new();
        for i in 0..pipeline_count {
            frag_modules.push(create_shader_module(device, binaries.get(&format!("frag{i}"))?)?);
        }

        // Push constants.
        let pc_stages = vk::ShaderStageFlags::VERTEX;
        let pc_size = std::mem::size_of::<Vec4>() as u32;
        let pc_range = vk::PushConstantRange {
            stage_flags: pc_stages,
            offset: 0,
            size: pc_size,
        };
        let pipeline_layout = make_pipeline_layout_with_push_constants(device, &[], &[pc_range])?;

        // Pipelines or shader objects.
        let shader_flags = if params.use_execution_set {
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
                &[pc_range],
            );
            create_shader(device, &create_info)
        };
        let mut vert_shader_object: Option<ShaderObject<'_>> = None;
        let mut frag_shader_objects: Vec<ShaderObject<'_>> = Vec::new();
        if params.shader_objects {
            vert_shader_object = Some(make_shader_object(vk::ShaderStageFlags::VERTEX, "vert")?);
            for i in 0..pipeline_count {
                frag_shader_objects.push(make_shader_object(vk::ShaderStageFlags::FRAGMENT, &format!("frag{i}"))?);
            }
        }
        let mut pipelines = Vec::new();
        for frag_module in frag_modules.iter().filter(|_| !params.shader_objects) {
            pipelines.push(build_draw_pipeline(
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
                    dynamic_stride: false,
                    dynamic_patch_control_points: false,
                    no_vertex_input: false,
                    extra_attribute: false,
                    indirect_bindable: params.use_execution_set,
                    construction: params.construction,
                    depth_test: false,
                    rendering: None,
                },
            )?);
        }

        // Indirect execution set.
        let mut ies_manager: Option<ExecutionSetManagerExt<'_>> = None;
        if params.use_execution_set {
            let mut manager = if params.shader_objects {
                // The vertex shader goes first in the set, followed by the fragment shaders (the only ones overwritten).
                let vert_shader = vert_shader_object.as_ref().ok_or_else(missing_shader)?;
                let stage_infos = [
                    (vert_shader.get(), Vec::new()),
                    (frag_shader_objects[0].get(), Vec::new()),
                ];
                let mut manager =
                    ExecutionSetManagerExt::new_shader(device, &stage_infos, &[pc_range], pipeline_count + 1)?;
                for (i, frag_shader) in frag_shader_objects.iter().enumerate() {
                    manager.add_shader(i as u32 + 1, frag_shader.get());
                }
                manager
            } else {
                let mut manager = ExecutionSetManagerExt::new_pipeline(device, *pipelines[0], pipeline_count)?;
                // Overwrite all pipelines in the set.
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

        // Vertex data and vertex buffers. A triangle strip from 0..1 will be offset in each quadrant with push constants.
        let vtx_positions: Vec<Vec4> = vec![
            [0.0, 0.0, 0.0, 1.0],
            [0.0, 1.0, 0.0, 1.0],
            [1.0, 0.0, 0.0, 1.0],
            [1.0, 1.0, 0.0, 1.0],
        ];
        let (vtx_buffer, _) = make_address_buffer(context, &vtx_positions, vk::BufferUsageFlags::VERTEX_BUFFER)?;

        // Offsets for push constants. This will determine the quadrant order: which quadrant gets which color.
        // Proceed one row at a time from top to bottom, and in each row from left to right.
        let offsets: [Vec4; 4] = [
            [-1.0, -1.0, 0.0, 0.0],
            [0.0, -1.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
        ];

        // Indirect commands layout.
        let mut cmds_layout_builder = IndirectCommandsLayoutBuilderExt::new(
            vk::IndirectCommandsLayoutUsageFlagsEXT::empty(),
            stage_flags,
            *pipeline_layout,
        );
        if params.use_execution_set {
            let offset = cmds_layout_builder.get_stream_range();
            cmds_layout_builder.add_execution_set_token(
                offset,
                if params.shader_objects {
                    vk::IndirectExecutionSetInfoTypeEXT::SHADER_OBJECTS
                } else {
                    vk::IndirectExecutionSetInfoTypeEXT::PIPELINES
                },
                stage_flags,
            );
        }
        let offset = cmds_layout_builder.get_stream_range();
        cmds_layout_builder.add_push_constant_token(offset, pc_range);
        let offset = cmds_layout_builder.get_stream_range();
        cmds_layout_builder.add_draw_token(offset);
        let cmds_layout = cmds_layout_builder.build(device)?;

        // DGC buffer.
        let vertex_count = vtx_positions.len() as u32;
        let draw_cmd = vk::DrawIndirectCommand {
            vertex_count,
            instance_count: 1,
            first_vertex: 0,
            first_instance: 0,
        };
        let sequence_count = if params.use_execution_set {
            pipeline_count
        } else {
            pipeline_count + 1
        };

        // As explained upstream, we have 4 different cases:
        // - If not using IES: 2 normal draws and 2 DGC draws, in the order given, each using 2 of the 4 PC offsets.
        // - If using IES: 3 DGC draws and 1 normal draw, in the order given.
        let dgc_first = params.order == Order::DgcNormal;
        let first_dgc_pc_index = match (params.use_execution_set, dgc_first) {
            (true, true) => 0,
            (true, false) => 1,
            (false, true) => 0,
            (false, false) => 2,
        };
        let first_normal_pc_index = match (params.use_execution_set, dgc_first) {
            (true, true) => 3,
            (true, false) => 0,
            (false, true) => 2,
            (false, false) => 0,
        };
        let normal_draw_count = if params.use_execution_set { 1u32 } else { 2 };

        let mut dgc_data: Vec<u32> = Vec::new();
        for i in 0..sequence_count {
            if params.use_execution_set {
                if params.shader_objects {
                    dgc_data.push(0); // Vertex shader index is constant.
                    dgc_data.push(i + 1); // Fragment shader index for sequence i.
                } else {
                    dgc_data.push(i); // Pipeline index.
                }
            }
            let pc_index = (first_dgc_pc_index + i) as usize;
            push_back_element(&mut dgc_data, &offsets[pc_index]); // Push constants.
            push_back_element(&mut dgc_data, &draw_cmd); // Draw command.
        }

        let dgc_buffer_size = std::mem::size_of_val(dgc_data.as_slice()) as vk::DeviceSize;
        let dgc_buffer = DgcBuffer::new(
            context,
            dgc_buffer_size,
            vk::BufferUsageFlags::empty(),
            MemoryRequirement::HOST_VISIBLE,
        )?;
        {
            let alloc = dgc_buffer.get_allocation();
            // SAFETY: the buffer was created with the size of the data.
            unsafe {
                std::ptr::copy_nonoverlapping(
                    dgc_data.as_ptr().cast::<u8>(),
                    alloc.get_host_ptr(),
                    dgc_buffer_size as usize,
                );
            };
            flush_alloc(device, alloc)?;
        }

        // Preprocess buffer.
        let preprocess_pipeline = if params.use_execution_set || params.shader_objects {
            vk::Pipeline::null()
        } else {
            *pipelines[0]
        };
        let mut preprocess_shaders: Vec<vk::ShaderEXT> = Vec::new();
        if !params.use_execution_set && params.shader_objects {
            let vert_shader = vert_shader_object.as_ref().ok_or_else(missing_shader)?;
            preprocess_shaders.push(vert_shader.get());
            preprocess_shaders.push(frag_shader_objects[0].get());
        }
        let preprocess_buffer = PreprocessBufferExt::new_with_shaders(
            context,
            ies_handle,
            cmds_layout.get(),
            sequence_count,
            0,
            preprocess_pipeline,
            &preprocess_shaders,
            0,
        )?;

        // Submit commands.
        let cmd_pool = make_command_pool(device, context.get_universal_queue_family_index())?;
        let cmd_buffer_owner = allocate_command_buffer(device, *cmd_pool, vk::CommandBufferLevel::PRIMARY)?;
        let cmd_buffer = cmd_buffer_owner.get();
        begin_command_buffer(device, cmd_buffer)?;

        let clear_color: Vec4 = [0.0, 0.0, 0.0, 1.0]; // Different from other colors due to the red value.
        let render_area = make_rect_2d(0, 0, fb_extent, fb_extent);
        let clear_value = vk::ClearValue {
            color: vk::ClearColorValue { float32: clear_color },
        };
        if params.shader_objects {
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

        // `GraphicsPipelineWrapper::bind` of a pipeline, or of a vertex and fragment shader pair with the states set one by one.
        let bind_pipeline = |index: usize| -> Result<(), TestError> {
            if params.shader_objects {
                let vertex_bindings = [vk::VertexInputBindingDescription2EXT {
                    binding: 0,
                    stride: std::mem::size_of::<Vec4>() as u32,
                    input_rate: vk::VertexInputRate::VERTEX,
                    divisor: 1,
                    ..Default::default()
                }];
                let vertex_attributes = [vk::VertexInputAttributeDescription2EXT {
                    location: 0,
                    binding: 0,
                    format: vk::Format::R32G32B32A32_SFLOAT,
                    offset: 0,
                    ..Default::default()
                }];
                let vert_shader = vert_shader_object.as_ref().ok_or_else(missing_shader)?;
                bind_shaders_with_nulls(
                    context,
                    cmd_buffer,
                    &[
                        (vk::ShaderStageFlags::VERTEX, vert_shader.get()),
                        (vk::ShaderStageFlags::FRAGMENT, frag_shader_objects[index].get()),
                    ],
                );
                bind_shader_object_state(
                    context,
                    cmd_buffer,
                    vk::PrimitiveTopology::TRIANGLE_STRIP,
                    0,
                    (fb_extent, fb_extent),
                    Some((&vertex_bindings[..], &vertex_attributes[..])),
                );
            } else {
                unsafe { device.cmd_bind_pipeline(cmd_buffer, vk::PipelineBindPoint::GRAPHICS, *pipelines[index]) };
            }
            Ok(())
        };

        let normal_draws = |device: &Device| {
            for i in 0..normal_draw_count {
                let offset = offsets[(first_normal_pc_index + i) as usize];
                let bytes: Vec<u8> = offset.iter().flat_map(|value| value.to_ne_bytes()).collect();
                unsafe {
                    device.cmd_push_constants(cmd_buffer, *pipeline_layout, pc_stages, 0, &bytes);
                    device.cmd_draw(cmd_buffer, vertex_count, 1, 0, 0);
                }
            }
        };

        unsafe {
            device.cmd_bind_vertex_buffers(cmd_buffer, 0, &[vtx_buffer.get()], &[0]);
        }
        // Initial shader state. Note we bind the last pipeline to make things more interesting.
        bind_pipeline(pipeline_count as usize - 1)?;

        if !dgc_first {
            normal_draws(device);
        }

        {
            let cmds_info = if params.shader_objects {
                DgcGenCmdsInfo::new_with_shaders(
                    stage_flags,
                    ies_handle,
                    cmds_layout.get(),
                    dgc_buffer.get_device_address(),
                    dgc_buffer.get_size(),
                    preprocess_buffer.get_device_address(),
                    preprocess_buffer.get_size(),
                    sequence_count,
                    0,
                    0,
                    &preprocess_shaders,
                )
            } else {
                DgcGenCmdsInfo::new(
                    stage_flags,
                    ies_handle,
                    cmds_layout.get(),
                    dgc_buffer.get_device_address(),
                    dgc_buffer.get_size(),
                    preprocess_buffer.get_device_address(),
                    preprocess_buffer.get_size(),
                    sequence_count,
                    0,
                    0,
                    preprocess_pipeline,
                )
            };
            unsafe { device.cmd_execute_generated_commands_ext(cmd_buffer, false, cmds_info.get()) };
        }

        if dgc_first {
            if params.use_execution_set {
                // We bind the first pipeline to make things more interesting.
                bind_pipeline(0)?;
            }
            normal_draws(device);
        }

        if params.shader_objects {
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

        let reference: Vec<Vec4> = if params.use_execution_set {
            // Pixel order must match the order of the push constant offsets.
            let mut reference = vec![[0.0f32; 4]; 4];
            let mut itr = 0usize;
            if !dgc_first {
                reference[itr] = *frag_colors.last().expect("colors");
                itr += 1;
            }
            for color in &frag_colors {
                reference[itr] = *color;
                itr += 1;
            }
            if dgc_first {
                reference[itr] = frag_colors[0];
            }
            reference
        } else {
            vec![frag_colors[0]; 4]
        };

        if !float_threshold_compare(result, &reference, [0.0; 4]) {
            return Ok(TestStatus::fail(
                "Unexpected results in color buffer; check log for details",
            ));
        }
        Ok(TestStatus::pass("Pass"))
    }
}

/// A shader object the case did not create was asked for.
fn missing_shader() -> TestError {
    TestError::InternalError("a shader object of a case without shader objects was requested".to_string())
}

/// The `reuse_dgc_for_normal_*` cases, by their full dotted path in `dgc`.
pub fn create_dgc_graphics_misc_reuse_tests_ext() -> Vec<(String, Box<dyn TestCase>)> {
    let mut cases: Vec<(String, Box<dyn TestCase>)> = Vec::new();
    for (construction, shader_objects, suffix) in [
        (Construction::Monolithic, false, "monolithic"),
        (Construction::FastLinked, false, "fast_lib"),
        (Construction::LinkTimeOptimized, false, "optimized_lib"),
        (Construction::Monolithic, true, "unlinked_spirv"),
    ] {
        for (order, order_suffix) in [
            (Order::NormalDgc, "_order_normal_dgc"),
            (Order::DgcNormal, "_order_dgc_normal"),
        ] {
            for use_execution_set in [false, true] {
                let name = format!(
                    "reuse_dgc_for_normal_{suffix}{order_suffix}{}",
                    if use_execution_set { "_execution_set" } else { "" }
                );
                cases.push((
                    format!("ext.graphics.misc.{name}"),
                    Box::new(ReuseCase {
                        name,
                        params: Params {
                            construction,
                            shader_objects,
                            order,
                            use_execution_set,
                        },
                    }) as Box<dyn TestCase>,
                ));
            }
        }
    }
    cases
}
