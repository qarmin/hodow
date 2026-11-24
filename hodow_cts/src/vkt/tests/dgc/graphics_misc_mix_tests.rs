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
// Modifications: rewritten in Rust for hodow_cts. The programs are in `shaders/manifest/dgc_graphics_misc.toml` (cases `mix_normal_dgc` and
// `mix_normal_dgc_mesh`, `scripts/gen_dgc_graphics_misc_manifest.py`). All flavours of `mix_normal_dgc*` are here: pipelines or shader objects
// (dynamic rendering), vertex or mesh shading. The non-mesh pipelines have a different cull mode and depth state per use, so they are made by a
// builder of this file; the mesh ones by `build_mesh_pipeline`.
//
// Here: NormalDGCMixInstance: a 16x16 framebuffer in four areas; the left-to-right, top-to-bottom areas alternate normal point draws (depth
// test LESS, back face culling) and DGC triangle strip draws (no depth test, front face culling), one execute per DGC area.

use vulkanalia::prelude::v1_0::*;
use vulkanalia::vk::{
    DeviceV1_3, ExtDeviceGeneratedCommandsExtensionDeviceCommands, ExtMeshShaderExtensionDeviceCommands,
    ExtShaderObjectExtensionDeviceCommands,
};

use crate::generated::shaders::dgc_graphics_misc::ALL_SHARED_PROGRAM;
use crate::tcu::{TestError, TestOutcome, TestStatus};
use crate::vk::VkResultExt;
use crate::vk::builder_util::{
    DescriptorPoolBuilder, DescriptorSetLayoutBuilder, DescriptorSetUpdateBuilder, Location,
};
use crate::vk::cmd_util::{begin_command_buffer, end_command_buffer, end_render_pass, make_rect_2d};
use crate::vk::image_util::{make_image_memory_barrier, make_image_subresource_range};
use crate::vk::mem_util::MemoryRequirement;
use crate::vk::obj_util::{
    allocate_command_buffer, make_command_pool, make_descriptor_buffer_info, make_descriptor_set, make_framebuffer,
    make_pipeline_layout_with_push_constants,
};
pub use crate::vk::programs::SharedProgram;
use crate::vk::programs::{BinaryCollection, create_shader_module};
use crate::vk::ref_util::Unique;
use crate::vkt::tests::dgc::graphics_draw_tests::{
    bind_shader_object_state, bind_shaders_with_nulls, copy_image_to_buffer, float_threshold_compare, push_back_element,
};
use crate::vkt::tests::dgc::graphics_mesh_util::{MeshPipeline, MeshPipelineOptions, MeshStages, build_mesh_pipeline};
use crate::vkt::tests::dgc::graphics_misc_tests::{DepthTarget, make_color_depth_render_pass, write_buffer_bytes};
use crate::vkt::tests::dgc::util_ext::{
    DgcBuffer, DgcGenCmdsInfo, ExecutionSetManagerExt, IndirectCommandsLayoutBuilderExt, PreprocessBufferExt,
    check_dgc_ext_support, create_dgc_shader, preprocess_to_execute_barrier_ext, submit_and_wait_with_preprocess,
};
use crate::vkt::tests::draw::util::ImageWithBuffer;
use crate::vkt::tests::shader_object::util::{ShaderObject, create_shader, shader_create_info};
use crate::vkt::{Context, TestCase, TestInstance};

type Vec4 = [f32; 4];

#[derive(Clone, Copy)]
struct Params {
    preprocess: bool,
    use_execution_set: bool,
    use_vbo_token: bool,
    mesh: bool,
    shader_objects: bool,
}

impl Params {
    /// `NormalDGCMixInstance::Params::getShaderStages`
    fn shader_stages(self) -> vk::ShaderStageFlags {
        vk::ShaderStageFlags::FRAGMENT
            | if self.mesh {
                vk::ShaderStageFlags::MESH_EXT
            } else {
                vk::ShaderStageFlags::VERTEX
            }
    }
}

struct MixCase {
    name: String,
    params: Params,
}

impl TestCase for MixCase {
    fn name(&self) -> &str {
        &self.name
    }

    /// `NormalDGCMixCase::checkSupport`
    fn check_support(&self, context: &Context<'_>) -> Result<(), TestError> {
        let params = self.params;
        let stages = params.shader_stages();
        let bind_stages = if params.use_execution_set {
            stages
        } else {
            vk::ShaderStageFlags::empty()
        };
        let (bind_stages_pipeline, bind_stages_shader_object) = if params.shader_objects {
            (vk::ShaderStageFlags::empty(), bind_stages)
        } else {
            (bind_stages, vk::ShaderStageFlags::empty())
        };
        check_dgc_ext_support(
            context,
            stages,
            bind_stages_pipeline,
            bind_stages_shader_object,
            vk::IndirectCommandsInputModeFlagsEXT::empty(),
            false,
        )?;

        if params.shader_objects {
            context.require_device_functionality("VK_EXT_shader_object")?;
        }
        if params.mesh {
            context.require_device_functionality("VK_EXT_mesh_shader")?;
        }
        Ok(())
    }

    fn programs(&self) -> BinaryCollection {
        let wanted = if self.params.mesh {
            "mix_normal_dgc_mesh"
        } else {
            "mix_normal_dgc"
        };
        ALL_SHARED_PROGRAM
            .iter()
            .find(|program| program.name == wanted)
            .map_or(BinaryCollection::new(&[]), |program| program.programs)
    }

    fn create_instance<'a>(&'a self, context: &'a Context<'a>) -> Box<dyn TestInstance + 'a> {
        Box::new(MixInstance {
            context,
            params: self.params,
        })
    }
}

struct MixInstance<'a> {
    context: &'a Context<'a>,
    params: Params,
}

/// The pipeline of a vertex shading draw or of a mesh shading one.
enum MixPipeline<'a> {
    Plain(Unique<'a, vk::Pipeline>),
    Mesh(MeshPipeline<'a>),
}

impl MixPipeline<'_> {
    fn get(&self) -> vk::Pipeline {
        match self {
            MixPipeline::Plain(pipeline) => **pipeline,
            MixPipeline::Mesh(pipeline) => **pipeline,
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn make_mix_pipeline<'a>(
    device: &'a Device,
    pipeline_layout: vk::PipelineLayout,
    render_pass: vk::RenderPass,
    vert: vk::ShaderModule,
    frag: vk::ShaderModule,
    extent: u32,
    topology: vk::PrimitiveTopology,
    cull_mode: vk::CullModeFlags,
    depth_test: bool,
    depth_compare: vk::CompareOp,
    dynamic_stride: bool,
    indirect_bindable: bool,
    dynamic_vertex_input: bool,
) -> Result<Unique<'a, vk::Pipeline>, TestError> {
    let entry = c"main";
    let stages = [
        vk::PipelineShaderStageCreateInfo::builder()
            .stage(vk::ShaderStageFlags::VERTEX)
            .module(vert)
            .name(entry.to_bytes_with_nul())
            .build(),
        vk::PipelineShaderStageCreateInfo::builder()
            .stage(vk::ShaderStageFlags::FRAGMENT)
            .module(frag)
            .name(entry.to_bytes_with_nul())
            .build(),
    ];
    let bindings = [vk::VertexInputBindingDescription::builder()
        .binding(0)
        .stride(std::mem::size_of::<Vec4>() as u32)
        .input_rate(vk::VertexInputRate::VERTEX)
        .build()];
    let attributes = [vk::VertexInputAttributeDescription::builder()
        .location(0)
        .binding(0)
        .format(vk::Format::R32G32B32A32_SFLOAT)
        .offset(0)
        .build()];
    // With the vertex input as dynamic state the static one is empty.
    let vertex_input = if dynamic_vertex_input {
        vk::PipelineVertexInputStateCreateInfo::builder()
    } else {
        vk::PipelineVertexInputStateCreateInfo::builder()
            .vertex_binding_descriptions(&bindings)
            .vertex_attribute_descriptions(&attributes)
    };
    let input_assembly = vk::PipelineInputAssemblyStateCreateInfo::builder()
        .topology(topology)
        .primitive_restart_enable(false);
    let viewports = [vk::Viewport {
        x: 0.0,
        y: 0.0,
        width: extent as f32,
        height: extent as f32,
        min_depth: 0.0,
        max_depth: 1.0,
    }];
    let scissors = [make_rect_2d(0, 0, extent, extent)];
    let viewport_state = vk::PipelineViewportStateCreateInfo::builder()
        .viewports(&viewports)
        .scissors(&scissors);
    let rasterization = vk::PipelineRasterizationStateCreateInfo::builder()
        .depth_clamp_enable(false)
        .rasterizer_discard_enable(false)
        .polygon_mode(vk::PolygonMode::FILL)
        .cull_mode(cull_mode)
        .front_face(vk::FrontFace::COUNTER_CLOCKWISE)
        .depth_bias_enable(false)
        .line_width(1.0);
    let multisample = vk::PipelineMultisampleStateCreateInfo::builder()
        .rasterization_samples(vk::SampleCountFlags::_1)
        .sample_shading_enable(false)
        .min_sample_shading(1.0);
    let stencil_op = vk::StencilOpState::builder()
        .fail_op(vk::StencilOp::KEEP)
        .pass_op(vk::StencilOp::KEEP)
        .depth_fail_op(vk::StencilOp::KEEP)
        .compare_op(vk::CompareOp::NEVER)
        .compare_mask(0xFF)
        .write_mask(0xFF)
        .reference(0)
        .build();
    let depth_stencil = vk::PipelineDepthStencilStateCreateInfo::builder()
        .depth_test_enable(depth_test)
        .depth_write_enable(depth_test)
        .depth_compare_op(depth_compare)
        .depth_bounds_test_enable(false)
        .stencil_test_enable(false)
        .front(stencil_op)
        .back(stencil_op)
        .min_depth_bounds(0.0)
        .max_depth_bounds(1.0);
    let blend_attachments = [vk::PipelineColorBlendAttachmentState::builder()
        .blend_enable(false)
        .color_write_mask(
            vk::ColorComponentFlags::R
                | vk::ColorComponentFlags::G
                | vk::ColorComponentFlags::B
                | vk::ColorComponentFlags::A,
        )
        .build()];
    let color_blend = vk::PipelineColorBlendStateCreateInfo::builder()
        .logic_op_enable(false)
        .attachments(&blend_attachments)
        .blend_constants([0.0; 4]);
    let mut dynamic_states: Vec<vk::DynamicState> = Vec::new();
    if dynamic_vertex_input {
        dynamic_states.push(vk::DynamicState::VERTEX_INPUT_EXT);
    }
    if dynamic_stride {
        dynamic_states.push(vk::DynamicState::VERTEX_INPUT_BINDING_STRIDE);
    }
    let dynamic_state = vk::PipelineDynamicStateCreateInfo::builder().dynamic_states(&dynamic_states);

    let flags2_info = vk::PipelineCreateFlags2CreateInfo {
        flags: vk::PipelineCreateFlags2::INDIRECT_BINDABLE_EXT,
        ..Default::default()
    };

    let mut builder = vk::GraphicsPipelineCreateInfo::builder()
        .stages(&stages)
        .vertex_input_state(&vertex_input)
        .input_assembly_state(&input_assembly)
        .viewport_state(&viewport_state)
        .rasterization_state(&rasterization)
        .multisample_state(&multisample)
        .depth_stencil_state(&depth_stencil)
        .color_blend_state(&color_blend)
        .layout(pipeline_layout)
        .render_pass(render_pass)
        .subpass(0);
    if !dynamic_states.is_empty() {
        builder = builder.dynamic_state(&dynamic_state);
    }
    let mut info = builder.build();
    if indirect_bindable {
        info.next = (&flags2_info as *const vk::PipelineCreateFlags2CreateInfo).cast();
    }
    let pipelines = unsafe { device.create_graphics_pipelines(vk::PipelineCache::null(), &[info], None) }
        .vk_check("vkCreateGraphicsPipelines")?;
    Ok(Unique::new(device, pipelines.0[0]))
}

/// The states of the pipeline of a draw, set dynamically for shader objects: the cull mode and depth test of `make_mix_pipeline`, with the
/// counter clockwise front face of the rasterization state (the shader object utility's default is clockwise).
fn set_mix_shader_object_state(
    context: &Context<'_>,
    cmd_buffer: vk::CommandBuffer,
    mesh: bool,
    topology: vk::PrimitiveTopology,
    cull_mode: vk::CullModeFlags,
    depth_compare: Option<vk::CompareOp>,
    extent: u32,
) {
    let device = context.get_device();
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
    bind_shader_object_state(
        context,
        cmd_buffer,
        topology,
        0,
        (extent, extent),
        if mesh {
            None
        } else {
            Some((&vertex_bindings[..], &vertex_attributes[..]))
        },
    );
    unsafe {
        device.cmd_set_cull_mode_ext(cmd_buffer, cull_mode);
        device.cmd_set_front_face_ext(cmd_buffer, vk::FrontFace::COUNTER_CLOCKWISE);
        device.cmd_set_depth_test_enable_ext(cmd_buffer, depth_compare.is_some());
        device.cmd_set_depth_write_enable_ext(cmd_buffer, depth_compare.is_some());
        device.cmd_set_depth_compare_op_ext(cmd_buffer, depth_compare.unwrap_or(vk::CompareOp::NEVER));
    }
}

impl TestInstance for MixInstance<'_> {
    /// `NormalDGCMixInstance::iterate`
    fn iterate(&mut self) -> TestOutcome {
        let context = self.context;
        let params = self.params;
        let device = context.get_device();
        let queue = context.get_universal_queue();
        let color_format = vk::Format::R8G8B8A8_UNORM;
        let depth_format = vk::Format::D16_UNORM;
        let color_usage = vk::ImageUsageFlags::COLOR_ATTACHMENT
            | vk::ImageUsageFlags::TRANSFER_DST
            | vk::ImageUsageFlags::TRANSFER_SRC;
        let depth_usage = vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT;
        let fb_extent = 16u32;
        let height_areas = 2u32;
        let width_areas = 2u32;
        let total_areas = height_areas * width_areas;
        let dgc_per_area_vertices = 4u32; // One for each corner.
        let normal_depth = 0.0f32;
        let dgc_depth = 1.0f32;
        let vertex_size = std::mem::size_of::<Vec4>() as u32;
        let shader_stages = params.shader_stages();

        let color_buffer = ImageWithBuffer::new(context, fb_extent, fb_extent, color_format, color_usage, 4)?;
        let depth_buffer = DepthTarget::new(context, fb_extent, fb_extent, depth_format, depth_usage)?;

        // Normal draws will draw one point per pixel, while DGC draws will use triangle strips covering each quadrant. We'll cover 4
        // quadrants from top to bottom and, in each row, from left to right alternating normal draw and DGC. Note we must store vertices
        // quad by quad, not exactly row by row.
        let area_offsets: [Vec4; 4] = [
            [-1.0, -1.0, 0.0, 0.0],
            [0.0, -1.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
        ];
        let area_extent = fb_extent / width_areas;
        let mut normal_vertices: Vec<Vec4> = Vec::with_capacity((fb_extent * fb_extent) as usize);
        for offset in &area_offsets {
            for y in 0..area_extent {
                for x in 0..area_extent {
                    let x_center = (x as f32 + 0.5) / area_extent as f32 + offset[0];
                    let y_center = (y as f32 + 0.5) / area_extent as f32 + offset[1];
                    normal_vertices.push([x_center, y_center, normal_depth, 1.0]);
                }
            }
        }

        let vertex_buffer_usage = if params.mesh {
            vk::BufferUsageFlags::STORAGE_BUFFER
        } else {
            vk::BufferUsageFlags::VERTEX_BUFFER
        };
        let normal_vertex_buffer_size = std::mem::size_of_val(normal_vertices.as_slice()) as vk::DeviceSize;
        let normal_vertex_buffer = DgcBuffer::new(
            context,
            normal_vertex_buffer_size,
            vertex_buffer_usage,
            MemoryRequirement::HOST_VISIBLE,
        )?;
        // SAFETY: a Vec4 slice viewed as bytes.
        let normal_bytes = unsafe {
            std::slice::from_raw_parts(
                normal_vertices.as_ptr().cast::<u8>(),
                normal_vertex_buffer_size as usize,
            )
        };
        write_buffer_bytes(device, normal_vertex_buffer.get_allocation(), normal_bytes)?;

        // Note: clockwise in each quadrant.
        let dgc_vertices: Vec<Vec4> = vec![
            [-1.0, -1.0, dgc_depth, 1.0],
            [0.0, -1.0, dgc_depth, 1.0],
            [-1.0, 0.0, dgc_depth, 1.0],
            [0.0, 0.0, dgc_depth, 1.0],
            [0.0, -1.0, dgc_depth, 1.0],
            [1.0, -1.0, dgc_depth, 1.0],
            [0.0, 0.0, dgc_depth, 1.0],
            [1.0, 0.0, dgc_depth, 1.0],
            [-1.0, 0.0, dgc_depth, 1.0],
            [0.0, 0.0, dgc_depth, 1.0],
            [-1.0, 1.0, dgc_depth, 1.0],
            [0.0, 1.0, dgc_depth, 1.0],
            [0.0, 0.0, dgc_depth, 1.0],
            [1.0, 0.0, dgc_depth, 1.0],
            [0.0, 1.0, dgc_depth, 1.0],
            [1.0, 1.0, dgc_depth, 1.0],
        ];
        debug_assert_eq!(dgc_vertices.len() as u32, total_areas * dgc_per_area_vertices);

        // When not using VBO tokens, a normal buffer could be used but, to simplify things, DGC buffers can be used in all cases.
        let dgc_vertex_buffer_size = std::mem::size_of_val(dgc_vertices.as_slice()) as vk::DeviceSize;
        let dgc_vertex_buffer = DgcBuffer::new(
            context,
            dgc_vertex_buffer_size,
            vertex_buffer_usage,
            MemoryRequirement::HOST_VISIBLE,
        )?;
        // SAFETY: a Vec4 slice viewed as bytes.
        let dgc_vertex_bytes =
            unsafe { std::slice::from_raw_parts(dgc_vertices.as_ptr().cast::<u8>(), dgc_vertex_buffer_size as usize) };
        write_buffer_bytes(device, dgc_vertex_buffer.get_allocation(), dgc_vertex_bytes)?;

        // The mesh case uses a storage buffer for these vertices.
        let mesh_descriptors = if params.mesh {
            let desc_type = vk::DescriptorType::STORAGE_BUFFER;
            let set_layout = DescriptorSetLayoutBuilder::new()
                .add_single_binding(desc_type, shader_stages)
                .add_single_binding(desc_type, shader_stages)
                .build(device)?;
            // Normal and DGC buffers.
            let descriptor_pool = DescriptorPoolBuilder::new().add_type(desc_type, 2).build(
                device,
                vk::DescriptorPoolCreateFlags::FREE_DESCRIPTOR_SET,
                1,
            )?;
            let descriptor_set = make_descriptor_set(device, *descriptor_pool, set_layout.get())?;
            let normal_info = make_descriptor_buffer_info(normal_vertex_buffer.get(), 0, vk::WHOLE_SIZE);
            let dgc_info = make_descriptor_buffer_info(dgc_vertex_buffer.get(), 0, vk::WHOLE_SIZE);
            DescriptorSetUpdateBuilder::new()
                .write_single(descriptor_set.get(), Location::binding(0), desc_type, &normal_info)
                .write_single(descriptor_set.get(), Location::binding(1), desc_type, &dgc_info)
                .update(device);
            Some((set_layout, descriptor_pool, descriptor_set))
        } else {
            None
        };
        let set_layouts: Vec<vk::DescriptorSetLayout> = mesh_descriptors
            .iter()
            .map(|(set_layout, _, _)| set_layout.get())
            .collect();

        let mesh_pc_size = std::mem::size_of::<u32>() as u32;
        let mesh_pc_range = vk::PushConstantRange {
            stage_flags: shader_stages,
            offset: 0,
            size: mesh_pc_size,
        };
        let pc_ranges: Vec<vk::PushConstantRange> = if params.mesh { vec![mesh_pc_range] } else { Vec::new() };

        let pipeline_layout = make_pipeline_layout_with_push_constants(device, &set_layouts, &pc_ranges)?;
        let render_pass = make_color_depth_render_pass(device, color_format, depth_format)?;
        let framebuffer = make_framebuffer(
            device,
            *render_pass,
            &[*color_buffer.view, *depth_buffer.view],
            fb_extent,
            fb_extent,
            1,
        )?;

        let binaries = context.get_binary_collection();
        let (vert_module, mesh_points_module, mesh_strip_module) = if params.mesh {
            (
                None,
                Some(create_shader_module(device, binaries.get("mesh-points")?)?),
                Some(create_shader_module(device, binaries.get("mesh-strip")?)?),
            )
        } else {
            (Some(create_shader_module(device, binaries.get("vert")?)?), None, None)
        };
        let frag_module = create_shader_module(device, binaries.get("frag")?)?;

        // To simplify we're going to create all of them as DGC shaders, no matter if they're used in an IES or not.
        let features = context.get_device_features();
        let tess_feature = features.tessellation_shader != vk::FALSE;
        let geom_feature = features.geometry_shader != vk::FALSE;
        let mut frag_shader: Option<ShaderObject<'_>> = None;
        let mut vert_shader: Option<ShaderObject<'_>> = None;
        let mut mesh_points_shader: Option<ShaderObject<'_>> = None;
        let mut mesh_strip_shader: Option<ShaderObject<'_>> = None;
        if params.shader_objects {
            frag_shader = Some(create_dgc_shader(
                device,
                vk::ShaderStageFlags::FRAGMENT,
                &binaries.get("frag")?,
                &set_layouts,
                &pc_ranges,
                tess_feature,
                geom_feature,
            )?);
            if params.mesh {
                let create_mesh_shader = |name: &str| {
                    let binary = binaries.get(name)?;
                    let create_info = shader_create_info(
                        vk::ShaderCreateFlagsEXT::INDIRECT_BINDABLE | vk::ShaderCreateFlagsEXT::NO_TASK_SHADER,
                        vk::ShaderStageFlags::MESH_EXT,
                        vk::ShaderStageFlags::FRAGMENT,
                        vk::ShaderCodeTypeEXT::SPIRV,
                        std::mem::size_of_val(binary.spirv),
                        binary.spirv.as_ptr().cast(),
                        &set_layouts,
                        &pc_ranges,
                    );
                    create_shader(device, &create_info)
                };
                mesh_points_shader = Some(create_mesh_shader("mesh-points")?);
                mesh_strip_shader = Some(create_mesh_shader("mesh-strip")?);
            } else {
                vert_shader = Some(create_dgc_shader(
                    device,
                    vk::ShaderStageFlags::VERTEX,
                    &binaries.get("vert")?,
                    &set_layouts,
                    &pc_ranges,
                    tess_feature,
                    geom_feature,
                )?);
            }
        }

        let normal_topology = vk::PrimitiveTopology::POINT_LIST;
        let dgc_topology = vk::PrimitiveTopology::TRIANGLE_STRIP;
        let normal_cull_mode = vk::CullModeFlags::BACK;
        let dgc_cull_mode = vk::CullModeFlags::FRONT;
        let normal_depth_compare = Some(vk::CompareOp::LESS);
        let dgc_depth_compare: Option<vk::CompareOp> = None;

        let mut pipelines: Vec<MixPipeline<'_>> = Vec::with_capacity(2); // One normal, another one for DGC.
        if !params.shader_objects {
            if params.mesh {
                let stages = |mesh: vk::ShaderModule| MeshStages {
                    task: None,
                    mesh,
                    frag: Some(*frag_module),
                };
                pipelines.push(MixPipeline::Mesh(build_mesh_pipeline(
                    device,
                    *pipeline_layout,
                    *render_pass,
                    &stages(**mesh_points_module.as_ref().ok_or_else(missing_module)?),
                    (fb_extent, fb_extent),
                    &MeshPipelineOptions {
                        cull_mode: normal_cull_mode,
                        depth_compare: normal_depth_compare,
                        ..Default::default()
                    },
                )?));
                pipelines.push(MixPipeline::Mesh(build_mesh_pipeline(
                    device,
                    *pipeline_layout,
                    *render_pass,
                    &stages(**mesh_strip_module.as_ref().ok_or_else(missing_module)?),
                    (fb_extent, fb_extent),
                    &MeshPipelineOptions {
                        indirect_bindable: params.use_execution_set,
                        cull_mode: dgc_cull_mode,
                        depth_compare: dgc_depth_compare,
                        ..Default::default()
                    },
                )?));
            } else {
                let vert = **vert_module.as_ref().ok_or_else(missing_module)?;
                pipelines.push(MixPipeline::Plain(make_mix_pipeline(
                    device,
                    *pipeline_layout,
                    *render_pass,
                    vert,
                    *frag_module,
                    fb_extent,
                    normal_topology,
                    normal_cull_mode,
                    true,
                    vk::CompareOp::LESS,
                    false,
                    false,
                    false,
                )?));
                pipelines.push(MixPipeline::Plain(make_mix_pipeline(
                    device,
                    *pipeline_layout,
                    *render_pass,
                    vert,
                    *frag_module,
                    fb_extent,
                    dgc_topology,
                    dgc_cull_mode,
                    false,
                    vk::CompareOp::NEVER,
                    params.use_vbo_token,
                    params.use_execution_set,
                    false,
                )?));
            }
        }

        let ies_manager = if params.use_execution_set {
            if params.shader_objects {
                let ies_shader_count = 2u32; // vert or mesh + frag
                let other_shader = if params.mesh { &mesh_strip_shader } else { &vert_shader };
                let stage_infos = [
                    (
                        frag_shader.as_ref().ok_or_else(missing_module)?.get(),
                        set_layouts.clone(),
                    ),
                    (
                        other_shader.as_ref().ok_or_else(missing_module)?.get(),
                        set_layouts.clone(),
                    ),
                ];
                Some(ExecutionSetManagerExt::new_shader(
                    device,
                    &stage_infos,
                    &pc_ranges,
                    ies_shader_count,
                )?)
            } else {
                Some(ExecutionSetManagerExt::new_pipeline(device, pipelines[1].get(), 1)?)
            }
        } else {
            None
        };
        let ies = ies_manager
            .as_ref()
            .map_or(vk::IndirectExecutionSetEXT::null(), ExecutionSetManagerExt::get);

        let layout_flags = if params.preprocess {
            vk::IndirectCommandsLayoutUsageFlagsEXT::EXPLICIT_PREPROCESS
        } else {
            vk::IndirectCommandsLayoutUsageFlagsEXT::empty()
        };
        let mut cmds_layout_builder =
            IndirectCommandsLayoutBuilderExt::new(layout_flags, shader_stages, *pipeline_layout);
        if params.use_execution_set {
            let ies_info_type = if params.shader_objects {
                vk::IndirectExecutionSetInfoTypeEXT::SHADER_OBJECTS
            } else {
                vk::IndirectExecutionSetInfoTypeEXT::PIPELINES
            };
            cmds_layout_builder.add_execution_set_token(0, ies_info_type, shader_stages);
        }
        if params.use_vbo_token {
            debug_assert!(!params.mesh);
            let offset = cmds_layout_builder.get_stream_range();
            cmds_layout_builder.add_vertex_buffer_token(offset, 0);
        }
        if params.mesh {
            let offset = cmds_layout_builder.get_stream_range();
            cmds_layout_builder.add_push_constant_token(offset, mesh_pc_range);
            let offset = cmds_layout_builder.get_stream_range();
            cmds_layout_builder.add_draw_mesh_tasks_token(offset);
        } else {
            let offset = cmds_layout_builder.get_stream_range();
            cmds_layout_builder.add_draw_token(offset);
        }
        let cmds_layout = cmds_layout_builder.build(device)?;
        let dgc_stride = cmds_layout_builder.get_stream_stride();

        let dgc_draw_count = total_areas / 2;

        let mut dgc_data: Vec<u32> = Vec::new();
        let dgc_vertex_buffer_area_stride = dgc_per_area_vertices * vertex_size;
        let dgc_vertex_buffer_address = dgc_vertex_buffer.get_device_address();
        for i in 0..dgc_draw_count {
            let area_index = 2 * i + 1;
            if params.use_execution_set {
                if params.shader_objects {
                    // The fragment shader is stored in the first position, followed by the mesh or vertex one; in the DGC data buffer the
                    // indices go in stage bit order (vertex, fragment, mesh).
                    if params.mesh {
                        dgc_data.extend([0, 1]);
                    } else {
                        dgc_data.extend([1, 0]);
                    }
                } else {
                    dgc_data.push(0);
                }
            }
            if params.use_vbo_token {
                debug_assert!(!params.mesh);
                let bind_cmd = vk::BindVertexBufferIndirectCommandEXT {
                    buffer_address: dgc_vertex_buffer_address
                        + vk::DeviceAddress::from(area_index * dgc_vertex_buffer_area_stride),
                    size: dgc_vertex_buffer_area_stride,
                    stride: vertex_size,
                };
                push_back_element(&mut dgc_data, &bind_cmd);
            }
            if params.mesh {
                let first_vertex = dgc_per_area_vertices * area_index;
                dgc_data.push(first_vertex);
                let draw_cmd = vk::DrawMeshTasksIndirectCommandEXT {
                    group_count_x: 1,
                    group_count_y: 1,
                    group_count_z: 1,
                };
                push_back_element(&mut dgc_data, &draw_cmd);
            } else {
                let draw_cmd = vk::DrawIndirectCommand {
                    vertex_count: dgc_per_area_vertices,
                    instance_count: 1,
                    first_vertex: 0, // We'll use vertex buffer offsets instead of firstVertex offsets.
                    first_instance: 0,
                };
                push_back_element(&mut dgc_data, &draw_cmd);
            }
        }
        let cmds_buffer_size = std::mem::size_of_val(dgc_data.as_slice()) as vk::DeviceSize;
        let cmds_buffer = DgcBuffer::new(
            context,
            cmds_buffer_size,
            vk::BufferUsageFlags::empty(),
            MemoryRequirement::HOST_VISIBLE,
        )?;
        // SAFETY: a u32 slice viewed as bytes.
        let cmds_bytes =
            unsafe { std::slice::from_raw_parts(dgc_data.as_ptr().cast::<u8>(), cmds_buffer_size as usize) };
        write_buffer_bytes(device, cmds_buffer.get_allocation(), cmds_bytes)?;

        let preprocess_pipeline = if ies == vk::IndirectExecutionSetEXT::null() && !params.shader_objects {
            pipelines[1].get()
        } else {
            vk::Pipeline::null()
        };
        let mut preprocess_shaders: Vec<vk::ShaderEXT> = Vec::new();
        if params.shader_objects {
            let other_shader = if params.mesh { &mesh_strip_shader } else { &vert_shader };
            preprocess_shaders.push(frag_shader.as_ref().ok_or_else(missing_module)?.get());
            preprocess_shaders.push(other_shader.as_ref().ok_or_else(missing_module)?.get());
        }
        let mut preprocess_buffers = Vec::new();
        for _ in 0..dgc_draw_count {
            preprocess_buffers.push(PreprocessBufferExt::new_with_shaders(
                context,
                ies,
                cmds_layout.get(),
                1,
                0,
                preprocess_pipeline,
                &preprocess_shaders,
                0,
            )?);
        }

        let cmd_pool = make_command_pool(device, context.get_universal_queue_family_index())?;
        let cmd_buffer_owner = allocate_command_buffer(device, *cmd_pool, vk::CommandBufferLevel::PRIMARY)?;
        let cmd_buffer = cmd_buffer_owner.get();

        let mut cmd_infos = Vec::new();
        for (i, preprocess_buffer) in preprocess_buffers.iter().enumerate() {
            let dgc_address = cmds_buffer.get_device_address() + vk::DeviceAddress::from(dgc_stride * i as u32);
            cmd_infos.push(if params.shader_objects {
                DgcGenCmdsInfo::new_with_shaders(
                    shader_stages,
                    ies,
                    cmds_layout.get(),
                    dgc_address,
                    vk::DeviceSize::from(dgc_stride),
                    preprocess_buffer.get_device_address(),
                    preprocess_buffer.get_size(),
                    1,
                    0,
                    0,
                    &preprocess_shaders,
                )
            } else {
                DgcGenCmdsInfo::new(
                    shader_stages,
                    ies,
                    cmds_layout.get(),
                    dgc_address,
                    vk::DeviceSize::from(dgc_stride),
                    preprocess_buffer.get_device_address(),
                    preprocess_buffer.get_size(),
                    1,
                    0,
                    0,
                    preprocess_pipeline,
                )
            });
        }

        let preprocess_cmd_buffer = if params.preprocess {
            let owner = allocate_command_buffer(device, *cmd_pool, vk::CommandBufferLevel::PRIMARY)?;
            begin_command_buffer(device, owner.get())?;
            Some(owner)
        } else {
            None
        };

        begin_command_buffer(device, cmd_buffer)?;
        let bind_point = vk::PipelineBindPoint::GRAPHICS;
        let clear_values = [
            vk::ClearValue {
                color: vk::ClearColorValue { float32: [0.0; 4] },
            },
            vk::ClearValue {
                depth_stencil: vk::ClearDepthStencilValue { depth: 1.0, stencil: 0 },
            },
        ];

        // Descriptor sets: only used in mesh shader cases for the vertex buffers.
        if let Some((_, _, descriptor_set)) = &mesh_descriptors {
            unsafe {
                device.cmd_bind_descriptor_sets(
                    cmd_buffer,
                    bind_point,
                    *pipeline_layout,
                    0,
                    &[descriptor_set.get()],
                    &[] as &[u32],
                );
            }
        }

        let render_area = make_rect_2d(0, 0, fb_extent, fb_extent);
        if params.shader_objects {
            // Transition image layouts.
            let color_barrier = make_image_memory_barrier(
                vk::AccessFlags::empty(),
                vk::AccessFlags::COLOR_ATTACHMENT_READ | vk::AccessFlags::COLOR_ATTACHMENT_WRITE,
                vk::ImageLayout::UNDEFINED,
                vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
                color_buffer.image.get(),
                make_image_subresource_range(vk::ImageAspectFlags::COLOR, 0, 1, 0, 1),
            );
            let depth_barrier = make_image_memory_barrier(
                vk::AccessFlags::empty(),
                vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_READ | vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE,
                vk::ImageLayout::UNDEFINED,
                vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL,
                depth_buffer.image.get(),
                make_image_subresource_range(vk::ImageAspectFlags::DEPTH, 0, 1, 0, 1),
            );
            let color_attachment = [vk::RenderingAttachmentInfo::builder()
                .image_view(*color_buffer.view)
                .image_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
                .resolve_mode(vk::ResolveModeFlags::NONE)
                .load_op(vk::AttachmentLoadOp::CLEAR)
                .store_op(vk::AttachmentStoreOp::STORE)
                .clear_value(clear_values[0])
                .build()];
            let depth_attachment = vk::RenderingAttachmentInfo::builder()
                .image_view(*depth_buffer.view)
                .image_layout(vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL)
                .resolve_mode(vk::ResolveModeFlags::NONE)
                .load_op(vk::AttachmentLoadOp::CLEAR)
                .store_op(vk::AttachmentStoreOp::STORE)
                .clear_value(clear_values[1])
                .build();
            let rendering_info = vk::RenderingInfo::builder()
                .render_area(render_area)
                .layer_count(1)
                .view_mask(0)
                .color_attachments(&color_attachment)
                .depth_attachment(&depth_attachment);
            unsafe {
                device.cmd_pipeline_barrier(
                    cmd_buffer,
                    vk::PipelineStageFlags::TOP_OF_PIPE,
                    vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT
                        | vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS
                        | vk::PipelineStageFlags::LATE_FRAGMENT_TESTS,
                    vk::DependencyFlags::empty(),
                    &[] as &[vk::MemoryBarrier],
                    &[] as &[vk::BufferMemoryBarrier],
                    &[color_barrier, depth_barrier],
                );
                device.cmd_begin_rendering(cmd_buffer, &rendering_info);
            }
        } else {
            let begin_info = vk::RenderPassBeginInfo::builder()
                .render_pass(*render_pass)
                .framebuffer(*framebuffer)
                .render_area(render_area)
                .clear_values(&clear_values);
            unsafe { device.cmd_begin_render_pass(cmd_buffer, &begin_info, vk::SubpassContents::INLINE) };
        }

        let area_pixels = area_extent * area_extent;
        let normal_vertex_buffer_area_stride = vk::DeviceSize::from(vertex_size * area_pixels);

        for i in 0..dgc_draw_count {
            // First draw normally.
            {
                let area_idx = 2 * i;
                if !params.mesh {
                    let offset = normal_vertex_buffer_area_stride * vk::DeviceSize::from(area_idx);
                    unsafe { device.cmd_bind_vertex_buffers(cmd_buffer, 0, &[normal_vertex_buffer.get()], &[offset]) };
                }

                if params.shader_objects {
                    set_mix_shader_object_state(
                        context,
                        cmd_buffer,
                        params.mesh,
                        normal_topology,
                        normal_cull_mode,
                        normal_depth_compare,
                        fb_extent,
                    );
                    let other_shader = if params.mesh { &mesh_points_shader } else { &vert_shader };
                    let other_stage = if params.mesh {
                        vk::ShaderStageFlags::MESH_EXT
                    } else {
                        vk::ShaderStageFlags::VERTEX
                    };
                    bind_shaders_with_nulls(
                        context,
                        cmd_buffer,
                        &[
                            (other_stage, other_shader.as_ref().ok_or_else(missing_module)?.get()),
                            (
                                vk::ShaderStageFlags::FRAGMENT,
                                frag_shader.as_ref().ok_or_else(missing_module)?.get(),
                            ),
                        ],
                    );
                } else {
                    unsafe { device.cmd_bind_pipeline(cmd_buffer, bind_point, pipelines[0].get()) };
                }
                if params.mesh {
                    let first_vertex = area_idx * area_pixels;
                    unsafe {
                        device.cmd_push_constants(
                            cmd_buffer,
                            *pipeline_layout,
                            shader_stages,
                            0,
                            &first_vertex.to_ne_bytes(),
                        );
                        device.cmd_draw_mesh_tasks_ext(cmd_buffer, area_pixels, 1, 1);
                    }
                } else {
                    unsafe { device.cmd_draw(cmd_buffer, area_pixels, 1, 0, 0) };
                }
            }
            // Then draw with DGC.
            {
                // We need to bind the pipeline or shaders no matter if we use DGC execution sets or not.
                if params.shader_objects {
                    set_mix_shader_object_state(
                        context,
                        cmd_buffer,
                        params.mesh,
                        dgc_topology,
                        dgc_cull_mode,
                        dgc_depth_compare,
                        fb_extent,
                    );
                    let other_shader = if params.mesh { &mesh_strip_shader } else { &vert_shader };
                    let other_stage = if params.mesh {
                        vk::ShaderStageFlags::MESH_EXT
                    } else {
                        vk::ShaderStageFlags::VERTEX
                    };
                    bind_shaders_with_nulls(
                        context,
                        cmd_buffer,
                        &[
                            (other_stage, other_shader.as_ref().ok_or_else(missing_module)?.get()),
                            (
                                vk::ShaderStageFlags::FRAGMENT,
                                frag_shader.as_ref().ok_or_else(missing_module)?.get(),
                            ),
                        ],
                    );
                } else {
                    unsafe { device.cmd_bind_pipeline(cmd_buffer, bind_point, pipelines[1].get()) };
                }
                if !params.use_vbo_token && !params.mesh {
                    let offset = vk::DeviceSize::from(dgc_vertex_buffer_area_stride * (2 * i + 1));
                    unsafe { device.cmd_bind_vertex_buffers(cmd_buffer, 0, &[dgc_vertex_buffer.get()], &[offset]) };
                }
                let cmd_info = cmd_infos[i as usize].get();
                if let Some(preprocess_cmd_buffer) = &preprocess_cmd_buffer {
                    unsafe {
                        device.cmd_preprocess_generated_commands_ext(preprocess_cmd_buffer.get(), cmd_info, cmd_buffer)
                    };
                    preprocess_to_execute_barrier_ext(device, preprocess_cmd_buffer.get());
                }
                unsafe { device.cmd_execute_generated_commands_ext(cmd_buffer, params.preprocess, cmd_info) };
            }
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
        if let Some(preprocess_cmd_buffer) = &preprocess_cmd_buffer {
            end_command_buffer(device, preprocess_cmd_buffer.get())?;
        }
        submit_and_wait_with_preprocess(
            device,
            queue,
            cmd_buffer,
            preprocess_cmd_buffer
                .as_ref()
                .map_or(vk::CommandBuffer::null(), |owner| owner.get()),
        )?;

        let geom_color: Vec4 = [0.0, 0.0, 1.0, 1.0]; // Must match frag shader.
        let reference = vec![geom_color; (fb_extent * fb_extent) as usize];
        let result = color_buffer.read_bytes(device)?;
        if !float_threshold_compare(result, &reference, [0.0; 4]) {
            return Ok(TestStatus::fail(
                "Unexpected results found in color buffer; check log for details",
            ));
        }
        Ok(TestStatus::pass("Pass"))
    }
}

/// A module or shader object the flavour of the case does not create was asked for.
fn missing_module() -> TestError {
    TestError::InternalError("a shader the case's flavour does not build was requested".to_string())
}

/// The `mix_normal_dgc*` cases, by their full dotted path in `dgc`.
pub fn create_dgc_graphics_misc_mix_tests_ext() -> Vec<(String, Box<dyn TestCase>)> {
    let mut cases: Vec<(String, Box<dyn TestCase>)> = Vec::new();
    for shader_objects in [false, true] {
        for mesh in [false, true] {
            for preprocess in [false, true] {
                for use_execution_set in [false, true] {
                    for use_vbo_token in [false, true] {
                        if mesh && use_vbo_token {
                            continue;
                        }
                        let name = format!(
                            "mix_normal_dgc{}{}{}{}{}",
                            if shader_objects { "_shader_objects" } else { "" },
                            if mesh { "_mesh" } else { "" },
                            if preprocess { "_preprocess" } else { "" },
                            if use_execution_set { "_with_ies" } else { "" },
                            if use_vbo_token { "_with_vbo_token" } else { "" },
                        );
                        cases.push((
                            format!("ext.graphics.misc.{name}"),
                            Box::new(MixCase {
                                name,
                                params: Params {
                                    preprocess,
                                    use_execution_set,
                                    use_vbo_token,
                                    mesh,
                                    shader_objects,
                                },
                            }) as Box<dyn TestCase>,
                        ));
                    }
                }
            }
        }
    }
    cases
}
