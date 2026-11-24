// SPDX-License-Identifier: Apache-2.0
//
// Derived from VK-GL-CTS:
//   external/vulkancts/modules/vulkan/renderpass/vktDynamicRenderingLocalReadTests.cpp
// Upstream revision: see hodow_cts/upstream/COMMIT
//
// Copyright (c) 2023 The Khronos Group Inc.
// Copyright (c) 2023 Valve Corporation.
// Licensed under the Apache License, Version 2.0 (see LICENSE at the repo root).
//
// Modifications: rewritten in Rust for hodow_cts. `MappingWithShaderObjectOrSingleAttachmentTestInstance` for `interaction_with_shader_object`,
// `remap_single_attachment_{monolithic,fast_lib,shader_object}` (the fast linked one builds its four library parts by hand, the attachment
// location info in the fragment output one), and
// `MappingWithGraphicsPipelineLibraryTestInstance` for `interaction_with_graphics_pipeline_library` (two libraries linked by hand, the line width of
// the rasterization state is 1 where upstream leaves it 0). The monolithic
// pipelines are built here without `GraphicsPipelineWrapper`; the shader object flavours bind the two shaders and every state by hand (the
// binary construction of `interaction_with_shader_object` recreates both shaders from their binaries). The image logs are dropped.

use vulkanalia::prelude::v1_0::*;
use vulkanalia::vk::{
    DeviceV1_3, ExtShaderObjectExtensionDeviceCommands, KhrDynamicRenderingLocalReadExtensionDeviceCommands,
};

use super::dynamic_rendering_local_read_basic_tests::begin_secondary_rendering_buffer;
use crate::generated::shaders::renderpass_local_read_basic::{LRB_MAPPING_GPL, LRB_MAPPING_SO};
use crate::tcu::{TestError, TestOutcome, TestStatus};
use crate::vk::VkResultExt;
use crate::vk::builder_util::{DescriptorPoolBuilder, DescriptorSetLayoutBuilder};
use crate::vk::cmd_util::{begin_command_buffer, end_command_buffer, make_rect_2d, submit_commands_and_wait};
use crate::vk::image_util::{
    ImageWithMemory, make_image_memory_barrier, make_image_subresource_range, make_image_view,
};
use crate::vk::mem_util::{MemoryRequirement, invalidate_alloc};
use crate::vk::obj_util::{
    BufferWithMemory, allocate_command_buffer, make_buffer_create_info, make_command_pool, make_descriptor_set,
    make_memory_barrier, make_pipeline_layout,
};
use crate::vk::pipeline_construction::{PipelineConstructionType, check_pipeline_construction_requirements};
use crate::vk::programs::{BinaryCollection, create_shader_module};
use crate::vk::ref_util::Unique;
use crate::vkt::tests::shader_object::util::{
    ShaderObject, bind_graphics_shaders, create_shader, create_shader_from_binary, get_mesh_shader_features,
    get_shader_binary_data, make_shader_create_info, set_default_shader_object_dynamic_states,
};
use crate::vkt::{Context, TestCase, TestInstance};

const IMAGE_SIZE: u32 = 8;
const MAX_IMAGE_COUNT: u32 = 3;
const COLOR_FORMAT: vk::Format = vk::Format::R8G8B8A8_UNORM;

/// The attachment location sets of the three draws, indexed by draw (a static: the location infos point into it).
static COLOR_ATTACHMENT_LOCATIONS: [[u32; 3]; 3] = [[2, 0, 1], [0, 1, 2], [1, 2, 0]];

/// The `TestType`s of `MappingWithShaderObjectOrSingleAttachmentTestInstance` that are ported
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum MappingType {
    InteractionWithGraphicsPipelineLibrary,
    InteractionWithShaderObject,
    RemapSingleMonolithic,
    RemapSingleFastLib,
    RemapSingleShaderObject,
}

impl MappingType {
    fn is_remap_single(self) -> bool {
        matches!(
            self,
            MappingType::RemapSingleMonolithic | MappingType::RemapSingleFastLib | MappingType::RemapSingleShaderObject
        )
    }

    fn is_shader_object(self) -> bool {
        matches!(
            self,
            MappingType::InteractionWithShaderObject | MappingType::RemapSingleShaderObject
        )
    }

    /// `getRemapSingleConstructionType`: the binary construction type is what is left for `interaction_with_shader_object`.
    fn uses_binary_shaders(self) -> bool {
        self == MappingType::InteractionWithShaderObject
    }
}

pub(super) struct MappingLocalReadTestCase {
    pub(super) name: &'static str,
    pub(super) test_type: MappingType,
    pub(super) secondary: bool,
}

impl TestCase for MappingLocalReadTestCase {
    fn name(&self) -> &str {
        self.name
    }

    /// `LocalReadTestCase::checkSupport`
    fn check_support(&self, context: &Context<'_>) -> Result<(), TestError> {
        context.require_device_functionality("VK_KHR_dynamic_rendering_local_read")?;
        if matches!(
            self.test_type,
            MappingType::InteractionWithGraphicsPipelineLibrary | MappingType::RemapSingleFastLib
        ) {
            context.require_device_functionality("VK_EXT_graphics_pipeline_library")?;
        } else if self.test_type.is_shader_object() {
            context.require_device_functionality("VK_EXT_shader_object")?;
            check_pipeline_construction_requirements(context, PipelineConstructionType::ShaderObjectUnlinkedSpirv)?;
        } else {
            context.require_device_functionality("VK_EXT_extended_dynamic_state")?;
        }
        Ok(())
    }

    fn programs(&self) -> BinaryCollection {
        if self.test_type == MappingType::InteractionWithGraphicsPipelineLibrary {
            LRB_MAPPING_GPL.programs
        } else {
            LRB_MAPPING_SO.programs
        }
    }

    fn create_instance<'a>(&'a self, context: &'a Context<'a>) -> Box<dyn TestInstance + 'a> {
        Box::new(MappingLocalReadInstance {
            context,
            test_type: self.test_type,
            secondary: self.secondary,
        })
    }
}

struct MappingLocalReadInstance<'a> {
    context: &'a Context<'a>,
    test_type: MappingType,
    secondary: bool,
}

impl TestInstance for MappingLocalReadInstance<'_> {
    fn iterate(&mut self) -> TestOutcome {
        if self.test_type == MappingType::InteractionWithGraphicsPipelineLibrary {
            run_gpl(self.context, self.secondary)
        } else {
            run_mapping(self.context, self.test_type, self.secondary)
        }
    }
}

fn location_info(count: u32, locations: &[u32; 3]) -> vk::RenderingAttachmentLocationInfo {
    vk::RenderingAttachmentLocationInfo {
        s_type: vk::StructureType::RENDERING_ATTACHMENT_LOCATION_INFO,
        next: std::ptr::null(),
        color_attachment_count: count,
        color_attachment_locations: locations.as_ptr(),
    }
}

/// A monolithic pipeline for `image_count` colour attachments whose locations are given in the pipeline's rendering attachment location info.
fn make_monolithic_pipeline<'a>(
    device: &'a Device,
    layout: vk::PipelineLayout,
    vert: vk::ShaderModule,
    frag: vk::ShaderModule,
    image_count: u32,
    locations: &[u32; 3],
    fast_lib: Option<&mut Vec<Unique<'a, vk::Pipeline>>>,
) -> Result<Unique<'a, vk::Pipeline>, TestError> {
    let stages = [
        vk::PipelineShaderStageCreateInfo::builder()
            .stage(vk::ShaderStageFlags::VERTEX)
            .module(vert)
            .name(b"main\0")
            .build(),
        vk::PipelineShaderStageCreateInfo::builder()
            .stage(vk::ShaderStageFlags::FRAGMENT)
            .module(frag)
            .name(b"main\0")
            .build(),
    ];
    let vertex_input_state = vk::PipelineVertexInputStateCreateInfo::builder();
    let input_assembly_state =
        vk::PipelineInputAssemblyStateCreateInfo::builder().topology(vk::PrimitiveTopology::TRIANGLE_STRIP);
    let viewports = [vk::Viewport {
        x: 0.0,
        y: 0.0,
        width: IMAGE_SIZE as f32,
        height: IMAGE_SIZE as f32,
        min_depth: 0.0,
        max_depth: 1.0,
    }];
    // The scissors are dynamic with a count, so the state has none.
    let viewport_state = vk::PipelineViewportStateCreateInfo::builder().viewports(&viewports);
    let rasterization_state = vk::PipelineRasterizationStateCreateInfo::builder()
        .depth_clamp_enable(false)
        .rasterizer_discard_enable(false)
        .polygon_mode(vk::PolygonMode::FILL)
        .cull_mode(vk::CullModeFlags::NONE)
        .front_face(vk::FrontFace::COUNTER_CLOCKWISE)
        .depth_bias_enable(false)
        .line_width(1.0);
    let multisample_state = vk::PipelineMultisampleStateCreateInfo::builder()
        .rasterization_samples(vk::SampleCountFlags::_1)
        .sample_shading_enable(false)
        .min_sample_shading(1.0);
    let depth_stencil_state = vk::PipelineDepthStencilStateCreateInfo::builder();
    let blend_state = vk::PipelineColorBlendAttachmentState::builder()
        .blend_enable(false)
        .color_write_mask(vk::ColorComponentFlags::all())
        .build();
    let blend_states = vec![blend_state; image_count as usize];
    let color_blend_state = vk::PipelineColorBlendStateCreateInfo::builder().attachments(&blend_states);
    let dynamic_states = [vk::DynamicState::SCISSOR_WITH_COUNT];
    let dynamic_state = vk::PipelineDynamicStateCreateInfo::builder().dynamic_states(&dynamic_states);

    let color_formats = vec![COLOR_FORMAT; image_count as usize];
    let mut rendering_create_info = vk::PipelineRenderingCreateInfo::builder()
        .view_mask(0)
        .color_attachment_formats(&color_formats)
        .depth_attachment_format(vk::Format::UNDEFINED)
        .stencil_attachment_format(vk::Format::UNDEFINED);
    let mut attachment_locations = location_info(image_count, locations);

    if let Some(libraries) = fast_lib {
        // What `GraphicsPipelineWrapper` does for the fast linked construction type: the four parts as libraries (the attachment locations
        // go to the fragment output one), then one pipeline linking them.
        let create = |info: vk::GraphicsPipelineCreateInfo| -> Result<Unique<'a, vk::Pipeline>, TestError> {
            let pipelines = unsafe { device.create_graphics_pipelines(vk::PipelineCache::null(), &[info], None) }
                .vk_check("vkCreateGraphicsPipelines")?;
            Ok(Unique::new(device, pipelines.0[0]))
        };
        let rendering = vk::PipelineRenderingCreateInfo {
            view_mask: 0,
            color_attachment_count: image_count,
            color_attachment_formats: color_formats.as_ptr(),
            depth_attachment_format: vk::Format::UNDEFINED,
            stencil_attachment_format: vk::Format::UNDEFINED,
            ..Default::default()
        };
        let library_info = |flags: vk::GraphicsPipelineLibraryFlagsEXT| vk::GraphicsPipelineLibraryCreateInfoEXT {
            flags,
            ..Default::default()
        };

        let vertex_input_library_info = library_info(vk::GraphicsPipelineLibraryFlagsEXT::VERTEX_INPUT_INTERFACE);
        let mut vertex_input_info = vk::GraphicsPipelineCreateInfo::builder()
            .flags(vk::PipelineCreateFlags::LIBRARY_KHR)
            .layout(layout)
            .vertex_input_state(&vertex_input_state)
            .input_assembly_state(&input_assembly_state)
            .dynamic_state(&dynamic_state)
            .base_pipeline_index(0)
            .build();
        vertex_input_info.next = std::ptr::from_ref(&vertex_input_library_info).cast();
        let vertex_input_part = create(vertex_input_info)?;

        let pre_rasterization_library_info =
            library_info(vk::GraphicsPipelineLibraryFlagsEXT::PRE_RASTERIZATION_SHADERS);
        let mut pre_rasterization_rendering = rendering;
        pre_rasterization_rendering.next = std::ptr::from_ref(&pre_rasterization_library_info).cast();
        let mut pre_rasterization_info = vk::GraphicsPipelineCreateInfo::builder()
            .flags(vk::PipelineCreateFlags::LIBRARY_KHR)
            .layout(layout)
            .stages(&stages[..1])
            .viewport_state(&viewport_state)
            .rasterization_state(&rasterization_state)
            .dynamic_state(&dynamic_state)
            .render_pass(vk::RenderPass::null())
            .subpass(0)
            .base_pipeline_index(0)
            .build();
        pre_rasterization_info.next = std::ptr::from_ref(&pre_rasterization_rendering).cast();
        let pre_rasterization_part = create(pre_rasterization_info)?;

        let fragment_shader_library_info = library_info(vk::GraphicsPipelineLibraryFlagsEXT::FRAGMENT_SHADER);
        let mut fragment_shader_rendering = rendering;
        fragment_shader_rendering.next = std::ptr::from_ref(&fragment_shader_library_info).cast();
        let mut fragment_shader_info = vk::GraphicsPipelineCreateInfo::builder()
            .flags(vk::PipelineCreateFlags::LIBRARY_KHR)
            .layout(layout)
            .stages(&stages[1..])
            .multisample_state(&multisample_state)
            .depth_stencil_state(&depth_stencil_state)
            .dynamic_state(&dynamic_state)
            .render_pass(vk::RenderPass::null())
            .subpass(0)
            .base_pipeline_index(0)
            .build();
        fragment_shader_info.next = std::ptr::from_ref(&fragment_shader_rendering).cast();
        let fragment_shader_part = create(fragment_shader_info)?;

        let fragment_output_library_info = library_info(vk::GraphicsPipelineLibraryFlagsEXT::FRAGMENT_OUTPUT_INTERFACE);
        let mut fragment_output_rendering = rendering;
        fragment_output_rendering.next = std::ptr::from_ref(&fragment_output_library_info).cast();
        let mut fragment_output_locations = attachment_locations;
        fragment_output_locations.next = std::ptr::from_ref(&fragment_output_rendering).cast();
        let mut fragment_output_info = vk::GraphicsPipelineCreateInfo::builder()
            .flags(vk::PipelineCreateFlags::LIBRARY_KHR)
            .layout(layout)
            .multisample_state(&multisample_state)
            .color_blend_state(&color_blend_state)
            .dynamic_state(&dynamic_state)
            .render_pass(vk::RenderPass::null())
            .subpass(0)
            .base_pipeline_index(0)
            .build();
        fragment_output_info.next = std::ptr::from_ref(&fragment_output_locations).cast();
        let fragment_output_part = create(fragment_output_info)?;

        let handles = [
            *vertex_input_part,
            *pre_rasterization_part,
            *fragment_shader_part,
            *fragment_output_part,
        ];
        let link_info = vk::PipelineLibraryCreateInfoKHR::builder().libraries(&handles).build();
        let mut linked_info = vk::GraphicsPipelineCreateInfo::builder()
            .layout(layout)
            .base_pipeline_index(0)
            .build();
        linked_info.next = std::ptr::from_ref(&link_info).cast();
        let linked = create(linked_info)?;
        libraries.extend([
            vertex_input_part,
            pre_rasterization_part,
            fragment_shader_part,
            fragment_output_part,
        ]);
        return Ok(linked);
    }

    let info = vk::GraphicsPipelineCreateInfo::builder()
        .stages(&stages)
        .vertex_input_state(&vertex_input_state)
        .input_assembly_state(&input_assembly_state)
        .viewport_state(&viewport_state)
        .rasterization_state(&rasterization_state)
        .multisample_state(&multisample_state)
        .depth_stencil_state(&depth_stencil_state)
        .color_blend_state(&color_blend_state)
        .dynamic_state(&dynamic_state)
        .layout(layout)
        .render_pass(vk::RenderPass::null())
        .subpass(0)
        .base_pipeline_index(0)
        .push_next(&mut rendering_create_info)
        .push_next(&mut attachment_locations);
    let pipelines = unsafe { device.create_graphics_pipelines(vk::PipelineCache::null(), &[info], None) }
        .vk_check("vkCreateGraphicsPipelines")?;
    Ok(Unique::new(device, pipelines.0[0]))
}

/// A shader object of the given stage, made from SPIR-V or (the binary construction type) recreated from the binary of one made from SPIR-V.
fn make_mapping_shader<'a>(
    device: &'a Device,
    stage: vk::ShaderStageFlags,
    binary: &crate::vk::programs::ProgramBinary,
    from_binary: bool,
) -> Result<ShaderObject<'a>, TestError> {
    let create_info = make_shader_create_info(stage, binary, false, false, None, None);
    let spirv_shader = create_shader(device, &create_info)?;
    if !from_binary {
        return Ok(spirv_shader);
    }
    let code = get_shader_binary_data(device, spirv_shader.get())?;
    create_shader_from_binary(device, stage, &code, false, false, None)
}

/// The shader objects of the ESO flavours and everything that binds them.
struct ShaderObjectPipeline<'a> {
    vert: ShaderObject<'a>,
    frag: ShaderObject<'a>,
}

impl ShaderObjectPipeline<'_> {
    /// `GraphicsPipelineWrapper::bind` for shader objects: the two shaders and every state, the blend states of all `image_count` attachments.
    fn bind(&self, context: &Context<'_>, cmd: vk::CommandBuffer, image_count: u32) {
        let device = context.get_device();
        let mesh_features = if context.is_device_functionality_supported("VK_EXT_mesh_shader") {
            get_mesh_shader_features(context)
        } else {
            vk::PhysicalDeviceMeshShaderFeaturesEXT::default()
        };
        bind_graphics_shaders(
            device,
            cmd,
            self.vert.get(),
            vk::ShaderEXT::null(),
            vk::ShaderEXT::null(),
            vk::ShaderEXT::null(),
            self.frag.get(),
            mesh_features.task_shader != vk::FALSE,
            mesh_features.mesh_shader != vk::FALSE,
        );
        set_default_shader_object_dynamic_states(
            device,
            cmd,
            context.get_device_extensions(),
            vk::PrimitiveTopology::TRIANGLE_STRIP,
            false,
            false,
            IMAGE_SIZE,
            IMAGE_SIZE,
        );
        let blend_enables = vec![vk::FALSE; image_count as usize];
        let write_masks = vec![vk::ColorComponentFlags::all(); image_count as usize];
        unsafe {
            device.cmd_set_color_blend_enable_ext(cmd, 0, &blend_enables);
            device.cmd_set_color_write_mask_ext(cmd, 0, &write_masks);
        }
    }
}

/// `MappingWithShaderObjectOrSingleAttachmentTestInstance::iterate`
fn run_mapping(context: &Context<'_>, test_type: MappingType, secondary: bool) -> TestOutcome {
    let device = context.get_device();
    let allocator = context.get_default_allocator();

    let image_count = if test_type.is_remap_single() {
        1
    } else {
        MAX_IMAGE_COUNT
    };
    let draw_width = IMAGE_SIZE / 4;
    let extent = vk::Extent3D {
        width: IMAGE_SIZE,
        height: IMAGE_SIZE,
        depth: 1,
    };
    let layer_size = (IMAGE_SIZE * IMAGE_SIZE * 4) as usize;
    let full_srr = make_image_subresource_range(vk::ImageAspectFlags::COLOR, 0, 1, 0, image_count);

    // The colour attachments are the layers of one image (it has four, like upstream's ImageWithBuffer).
    let image_info = vk::ImageCreateInfo::builder()
        .image_type(vk::ImageType::_2D)
        .format(COLOR_FORMAT)
        .extent(extent)
        .mip_levels(1)
        .array_layers(4)
        .samples(vk::SampleCountFlags::_1)
        .tiling(vk::ImageTiling::OPTIMAL)
        .usage(vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::TRANSFER_SRC)
        .sharing_mode(vk::SharingMode::EXCLUSIVE)
        .initial_layout(vk::ImageLayout::UNDEFINED)
        .build();
    let image = ImageWithMemory::new(device, allocator, image_info, MemoryRequirement::ANY)?;
    let buffer = BufferWithMemory::new(
        device,
        allocator,
        make_buffer_create_info((4 * layer_size) as vk::DeviceSize, vk::BufferUsageFlags::TRANSFER_DST),
        MemoryRequirement::HOST_VISIBLE,
    )?;

    let mut image_views = Vec::new();
    for i in 0..image_count {
        image_views.push(make_image_view(
            device,
            image.get(),
            vk::ImageViewType::_2D,
            COLOR_FORMAT,
            make_image_subresource_range(vk::ImageAspectFlags::COLOR, 0, 1, i, 1),
        )?);
    }

    let layout = make_pipeline_layout(device, &[])?;
    let binaries = context.get_binary_collection();
    let use_shader_objects = test_type.is_shader_object();

    // With shader objects the same shaders serve every draw as the locations can be set at any moment; with pipelines the locations must
    // match the ones set with vkCmdSetRenderingAttachmentLocations, so every draw has its own pipeline.
    let mut pipelines: Vec<Unique<'_, vk::Pipeline>> = Vec::new();
    let mut libraries: Vec<Unique<'_, vk::Pipeline>> = Vec::new();
    let mut shader_object_pipeline: Option<ShaderObjectPipeline<'_>> = None;
    if use_shader_objects {
        shader_object_pipeline = Some(ShaderObjectPipeline {
            vert: make_mapping_shader(
                device,
                vk::ShaderStageFlags::VERTEX,
                &binaries.get("vert")?,
                test_type.uses_binary_shaders(),
            )?,
            frag: make_mapping_shader(
                device,
                vk::ShaderStageFlags::FRAGMENT,
                &binaries.get("frag")?,
                test_type.uses_binary_shaders(),
            )?,
        });
    } else {
        let vert_module = create_shader_module(device, binaries.get("vert")?)?;
        let frag_module = create_shader_module(device, binaries.get("frag")?)?;
        for locations in &COLOR_ATTACHMENT_LOCATIONS {
            pipelines.push(make_monolithic_pipeline(
                device,
                *layout,
                *vert_module,
                *frag_module,
                image_count,
                locations,
                (test_type == MappingType::RemapSingleFastLib).then_some(&mut libraries),
            )?);
        }
    }

    let initial_color_barrier = make_image_memory_barrier(
        vk::AccessFlags::empty(),
        vk::AccessFlags::COLOR_ATTACHMENT_WRITE,
        vk::ImageLayout::UNDEFINED,
        vk::ImageLayout::GENERAL,
        image.get(),
        full_srr,
    );
    let before_copy_barrier =
        make_memory_barrier(vk::AccessFlags::COLOR_ATTACHMENT_WRITE, vk::AccessFlags::TRANSFER_READ);

    let attachments: Vec<vk::RenderingAttachmentInfo> = image_views
        .iter()
        .map(|view| {
            vk::RenderingAttachmentInfo::builder()
                .image_view(**view)
                .image_layout(vk::ImageLayout::GENERAL)
                .resolve_mode(vk::ResolveModeFlags::NONE)
                .load_op(vk::AttachmentLoadOp::CLEAR)
                .store_op(vk::AttachmentStoreOp::STORE)
                .clear_value(vk::ClearValue {
                    color: vk::ClearColorValue {
                        float32: [1.0, 1.0, 1.0, 1.0],
                    },
                })
                .build()
        })
        .collect();
    let rendering_flags = if secondary {
        vk::RenderingFlags::CONTENTS_SECONDARY_COMMAND_BUFFERS
    } else {
        vk::RenderingFlags::empty()
    };
    let rendering_info = vk::RenderingInfo::builder()
        .flags(rendering_flags)
        .render_area(make_rect_2d(0, 0, IMAGE_SIZE, IMAGE_SIZE))
        .layer_count(1)
        .view_mask(0)
        .color_attachments(&attachments);

    let cmd_pool = make_command_pool(device, context.get_universal_queue_family_index())?;
    let cmd_buffer_owner = allocate_command_buffer(device, *cmd_pool, vk::CommandBufferLevel::PRIMARY)?;
    let cmd_buffer = cmd_buffer_owner.get();
    let mut secondary_buffers = Vec::new();
    if secondary {
        for _ in 0..COLOR_ATTACHMENT_LOCATIONS.len() {
            secondary_buffers.push(allocate_command_buffer(
                device,
                *cmd_pool,
                vk::CommandBufferLevel::SECONDARY,
            )?);
        }
    }

    let draw_width_i32 = draw_width as i32;
    let local_scissors = [
        make_rect_2d(draw_width_i32, 0, draw_width, IMAGE_SIZE),
        make_rect_2d(2 * draw_width_i32, 0, draw_width, IMAGE_SIZE),
        make_rect_2d(3 * draw_width_i32, 0, draw_width, IMAGE_SIZE),
    ];

    let record_render_pass = |cmd: vk::CommandBuffer, index: usize| {
        // When using multiple pipelines, each one must be bound for the proper draw. With only one (shader objects) it is bound on the first
        // call, and again in every secondary command buffer.
        if let Some(shaders) = &shader_object_pipeline {
            if index == 0 || secondary {
                shaders.bind(context, cmd, image_count);
            }
        } else {
            unsafe { device.cmd_bind_pipeline(cmd, vk::PipelineBindPoint::GRAPHICS, *pipelines[index]) };
        }
        unsafe {
            device.cmd_set_scissor_with_count_ext(cmd, &[local_scissors[index]]);
            device.cmd_draw(cmd, 4, 1, 0, 0);
        }
    };

    if secondary {
        let color_formats = vec![COLOR_FORMAT; image_count as usize];
        for (index, secondary_buffer) in secondary_buffers.iter().enumerate() {
            let locations = location_info(image_count, &COLOR_ATTACHMENT_LOCATIONS[index]);
            let cmd = secondary_buffer.get();
            begin_secondary_rendering_buffer(
                device,
                cmd,
                (&raw const locations).cast(),
                &color_formats,
                vk::Format::UNDEFINED,
                vk::Format::UNDEFINED,
                vk::SampleCountFlags::_1,
            )?;
            record_render_pass(cmd, index);
            end_command_buffer(device, cmd)?;
        }
    }

    begin_command_buffer(device, cmd_buffer)?;

    // Transition the layout of the image to general.
    unsafe {
        device.cmd_pipeline_barrier(
            cmd_buffer,
            vk::PipelineStageFlags::empty(),
            vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
            vk::DependencyFlags::empty(),
            &[] as &[vk::MemoryBarrier],
            &[] as &[vk::BufferMemoryBarrier],
            &[initial_color_barrier],
        );
        device.cmd_begin_rendering(cmd_buffer, &rendering_info);
    }

    // Render a fullscreen quad three times but use the scissor to limit it to a fragment of the framebuffer.
    for (draw_index, draw_locations) in COLOR_ATTACHMENT_LOCATIONS.iter().enumerate() {
        let locations = location_info(image_count, draw_locations);
        unsafe { device.cmd_set_rendering_attachment_locations_khr(cmd_buffer, &locations) };

        if secondary {
            unsafe { device.cmd_execute_commands(cmd_buffer, &[secondary_buffers[draw_index].get()]) };
        } else {
            record_render_pass(cmd_buffer, draw_index);
        }
    }

    let copy_region = vk::BufferImageCopy {
        buffer_offset: 0,
        buffer_row_length: 0,
        buffer_image_height: 0,
        image_subresource: vk::ImageSubresourceLayers {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            mip_level: 0,
            base_array_layer: 0,
            layer_count: image_count,
        },
        image_offset: vk::Offset3D { x: 0, y: 0, z: 0 },
        image_extent: extent,
    };
    unsafe {
        device.cmd_end_rendering(cmd_buffer);
        device.cmd_pipeline_barrier(
            cmd_buffer,
            vk::PipelineStageFlags::ALL_GRAPHICS,
            vk::PipelineStageFlags::TRANSFER,
            vk::DependencyFlags::empty(),
            &[before_copy_barrier],
            &[] as &[vk::BufferMemoryBarrier],
            &[] as &[vk::ImageMemoryBarrier],
        );
        device.cmd_copy_image_to_buffer(
            cmd_buffer,
            image.get(),
            vk::ImageLayout::GENERAL,
            buffer.get(),
            &[copy_region],
        );
    }
    end_command_buffer(device, cmd_buffer)?;
    submit_commands_and_wait(device, context.get_universal_queue(), cmd_buffer)?;

    let buffer_allocation = buffer.get_allocation();
    invalidate_alloc(device, buffer_allocation)?;
    // SAFETY: the buffer holds the four layers the copy wrote (the first `image_count` of them).
    let buffer_bytes =
        unsafe { std::slice::from_raw_parts(buffer_allocation.get_host_ptr().cast_const(), 4 * layer_size) };

    // Verify the attachments.
    let colors: [[u8; 4]; 4] = [
        [255, 255, 255, 255], // white, clear color, used always in first column
        [255, 0, 255, 255],   // pink, order of this and following colors is same as in shader
        [255, 255, 0, 255],   // yellow
        [0, 255, 255, 255],   // teal
    ];
    for image_index in 0..image_count as usize {
        let layer = &buffer_bytes[image_index * layer_size..(image_index + 1) * layer_size];

        // Check just the first row of each image.
        for fragment_index in 0..IMAGE_SIZE as usize {
            let quarter_index = fragment_index / draw_width as usize;
            let color_index = if quarter_index > 0 {
                COLOR_ATTACHMENT_LOCATIONS[image_index][quarter_index - 1] as usize + 1
            } else {
                0
            };
            if layer[fragment_index * 4..fragment_index * 4 + 4] != colors[color_index] {
                return Ok(TestStatus::fail("Fail"));
            }
        }
    }

    Ok(TestStatus::pass("Pass"))
}

/// `MappingWithGraphicsPipelineLibraryTestInstance::iterate`: a pipeline linked from a library with the shader stages, made with no valid colour
/// format, and a fragment output library that has the real formats.
fn run_gpl(context: &Context<'_>, secondary: bool) -> TestOutcome {
    let device = context.get_device();
    let allocator = context.get_default_allocator();

    let color_format = COLOR_FORMAT;
    let input_format = vk::Format::B8G8R8A8_UNORM;
    let extent = vk::Extent3D {
        width: IMAGE_SIZE,
        height: IMAGE_SIZE,
        depth: 1,
    };
    let isrr = make_image_subresource_range(vk::ImageAspectFlags::COLOR, 0, 1, 0, 1);

    const INPUTS_COUNT: usize = 3;
    let input_colors: [[f32; 4]; INPUTS_COUNT] = [[0.0, 0.0, 0.0, 1.0], [1.0, 0.0, 0.0, 0.0], [1.0, 1.0, 0.0, 0.0]];

    let make_image_info = |format: vk::Format, usage: vk::ImageUsageFlags| {
        vk::ImageCreateInfo::builder()
            .image_type(vk::ImageType::_2D)
            .format(format)
            .extent(extent)
            .mip_levels(1)
            .array_layers(1)
            .samples(vk::SampleCountFlags::_1)
            .tiling(vk::ImageTiling::OPTIMAL)
            .usage(usage)
            .sharing_mode(vk::SharingMode::EXCLUSIVE)
            .initial_layout(vk::ImageLayout::UNDEFINED)
            .build()
    };

    // The colour attachment and the buffer its contents are copied to.
    let color_image = ImageWithMemory::new(
        device,
        allocator,
        make_image_info(
            color_format,
            vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::TRANSFER_SRC,
        ),
        MemoryRequirement::ANY,
    )?;
    let color_view = make_image_view(device, color_image.get(), vk::ImageViewType::_2D, color_format, isrr)?;
    let buffer_size = (IMAGE_SIZE * IMAGE_SIZE * 4) as usize;
    let buffer = BufferWithMemory::new(
        device,
        allocator,
        make_buffer_create_info(buffer_size as vk::DeviceSize, vk::BufferUsageFlags::TRANSFER_DST),
        MemoryRequirement::HOST_VISIBLE,
    )?;

    // The input attachments.
    let mut input_images = Vec::new();
    let mut input_views = Vec::new();
    for _ in 0..INPUTS_COUNT {
        let image = ImageWithMemory::new(
            device,
            allocator,
            make_image_info(
                input_format,
                vk::ImageUsageFlags::COLOR_ATTACHMENT
                    | vk::ImageUsageFlags::INPUT_ATTACHMENT
                    | vk::ImageUsageFlags::TRANSFER_DST,
            ),
            MemoryRequirement::ANY,
        )?;
        input_views.push(make_image_view(
            device,
            image.get(),
            vk::ImageViewType::_2D,
            input_format,
            isrr,
        )?);
        input_images.push(image);
    }

    // The descriptor set.
    let descriptor_type = vk::DescriptorType::INPUT_ATTACHMENT;
    let descriptor_pool = DescriptorPoolBuilder::new()
        .add_type(descriptor_type, INPUTS_COUNT as u32)
        .build(device, vk::DescriptorPoolCreateFlags::FREE_DESCRIPTOR_SET, 1)?;
    let mut set_layout_builder = DescriptorSetLayoutBuilder::new();
    for _ in 0..INPUTS_COUNT {
        set_layout_builder = set_layout_builder.add_single_binding(descriptor_type, vk::ShaderStageFlags::FRAGMENT);
    }
    let set_layout = set_layout_builder.build(device)?;
    let descriptor_set = make_descriptor_set(device, *descriptor_pool, *set_layout)?;
    let image_infos: Vec<vk::DescriptorImageInfo> = input_views
        .iter()
        .map(|view| vk::DescriptorImageInfo {
            sampler: vk::Sampler::null(),
            image_view: **view,
            image_layout: vk::ImageLayout::GENERAL,
        })
        .collect();
    let writes: Vec<vk::WriteDescriptorSet> = image_infos
        .iter()
        .enumerate()
        .map(|(binding, info)| vk::WriteDescriptorSet {
            s_type: vk::StructureType::WRITE_DESCRIPTOR_SET,
            next: std::ptr::null(),
            dst_set: descriptor_set.get(),
            dst_binding: binding as u32,
            dst_array_element: 0,
            descriptor_count: 1,
            descriptor_type,
            image_info: info,
            buffer_info: std::ptr::null(),
            texel_buffer_view: std::ptr::null(),
        })
        .collect();
    unsafe { device.update_descriptor_sets(&writes, &[] as &[vk::CopyDescriptorSet]) };

    let layout = make_pipeline_layout(device, &[*set_layout])?;

    // The states the pipeline parts need.
    let vertex_input_state = vk::PipelineVertexInputStateCreateInfo::builder();
    let input_assembly_state =
        vk::PipelineInputAssemblyStateCreateInfo::builder().topology(vk::PrimitiveTopology::TRIANGLE_STRIP);
    let rasterization_state = vk::PipelineRasterizationStateCreateInfo::builder().line_width(1.0);
    let viewports = [vk::Viewport {
        x: 0.0,
        y: 0.0,
        width: IMAGE_SIZE as f32,
        height: IMAGE_SIZE as f32,
        min_depth: 0.0,
        max_depth: 1.0,
    }];
    let scissor = make_rect_2d(0, 0, IMAGE_SIZE, IMAGE_SIZE);
    let scissors = [scissor];
    let viewport_state = vk::PipelineViewportStateCreateInfo::builder()
        .viewports(&viewports)
        .scissors(&scissors);
    let multisample_state =
        vk::PipelineMultisampleStateCreateInfo::builder().rasterization_samples(vk::SampleCountFlags::_1);
    let depth_stencil_state = vk::PipelineDepthStencilStateCreateInfo::builder();

    // Render to the last attachment only.
    let mut blend_states = vec![vk::PipelineColorBlendAttachmentState::default(); INPUTS_COUNT + 1];
    blend_states[INPUTS_COUNT].color_write_mask = vk::ColorComponentFlags::all();
    let color_blend_state = vk::PipelineColorBlendStateCreateInfo::builder().attachments(&blend_states);

    let binaries = context.get_binary_collection();
    let vert_module = create_shader_module(device, binaries.get("vert")?)?;
    let frag_module = create_shader_module(device, binaries.get("frag")?)?;
    let stages = [
        vk::PipelineShaderStageCreateInfo::builder()
            .stage(vk::ShaderStageFlags::VERTEX)
            .module(*vert_module)
            .name(b"main\0")
            .build(),
        vk::PipelineShaderStageCreateInfo::builder()
            .stage(vk::ShaderStageFlags::FRAGMENT)
            .module(*frag_module)
            .name(b"main\0")
            .build(),
    ];

    // Provide no valid formats in VkPipelineRenderingCreateInfo for the shader stages in the pipeline library.
    let undefined_color_formats = vec![vk::Format::UNDEFINED; INPUTS_COUNT + 1];
    let mut shaders_rendering_info =
        vk::PipelineRenderingCreateInfo::builder().color_attachment_formats(&undefined_color_formats);
    let mut shaders_library_info = vk::GraphicsPipelineLibraryCreateInfoEXT {
        flags: vk::GraphicsPipelineLibraryFlagsEXT::VERTEX_INPUT_INTERFACE
            | vk::GraphicsPipelineLibraryFlagsEXT::PRE_RASTERIZATION_SHADERS
            | vk::GraphicsPipelineLibraryFlagsEXT::FRAGMENT_SHADER,
        ..Default::default()
    };
    let shaders_info = vk::GraphicsPipelineCreateInfo::builder()
        .flags(vk::PipelineCreateFlags::LIBRARY_KHR)
        .layout(*layout)
        .vertex_input_state(&vertex_input_state)
        .input_assembly_state(&input_assembly_state)
        .viewport_state(&viewport_state)
        .rasterization_state(&rasterization_state)
        .multisample_state(&multisample_state)
        .depth_stencil_state(&depth_stencil_state)
        .color_blend_state(&color_blend_state)
        .stages(&stages)
        .base_pipeline_index(0)
        .push_next(&mut shaders_library_info)
        .push_next(&mut shaders_rendering_info);
    let shaders_part = unsafe { device.create_graphics_pipelines(vk::PipelineCache::null(), &[shaders_info], None) }
        .vk_check("vkCreateGraphicsPipelines")?;
    let shaders_part = Unique::new(device, shaders_part.0[0]);

    // Provide the valid formats for the fragment output library.
    let mut attachment_formats = vec![input_format; INPUTS_COUNT + 1];
    attachment_formats[INPUTS_COUNT] = color_format;
    let mut fragment_output_rendering_info =
        vk::PipelineRenderingCreateInfo::builder().color_attachment_formats(&attachment_formats);
    let mut fragment_output_library_info = vk::GraphicsPipelineLibraryCreateInfoEXT {
        flags: vk::GraphicsPipelineLibraryFlagsEXT::FRAGMENT_OUTPUT_INTERFACE,
        ..Default::default()
    };
    let fragment_output_info = vk::GraphicsPipelineCreateInfo::builder()
        .flags(vk::PipelineCreateFlags::LIBRARY_KHR)
        .layout(*layout)
        .multisample_state(&multisample_state)
        .color_blend_state(&color_blend_state)
        .base_pipeline_index(0)
        .push_next(&mut fragment_output_library_info)
        .push_next(&mut fragment_output_rendering_info);
    let fragment_output_part =
        unsafe { device.create_graphics_pipelines(vk::PipelineCache::null(), &[fragment_output_info], None) }
            .vk_check("vkCreateGraphicsPipelines")?;
    let fragment_output_part = Unique::new(device, fragment_output_part.0[0]);

    // Merge the pipelines.
    let library_handles = [*shaders_part, *fragment_output_part];
    let mut linked_library_info = vk::PipelineLibraryCreateInfoKHR::builder().libraries(&library_handles);
    let linked_info = vk::GraphicsPipelineCreateInfo::builder()
        .layout(*layout)
        .base_pipeline_index(0)
        .push_next(&mut linked_library_info);
    let pipeline = unsafe { device.create_graphics_pipelines(vk::PipelineCache::null(), &[linked_info], None) }
        .vk_check("vkCreateGraphicsPipelines")?;
    let pipeline = Unique::new(device, pipeline.0[0]);

    let initial_color_barrier = make_image_memory_barrier(
        vk::AccessFlags::empty(),
        vk::AccessFlags::COLOR_ATTACHMENT_WRITE,
        vk::ImageLayout::UNDEFINED,
        vk::ImageLayout::GENERAL,
        color_image.get(),
        isrr,
    );
    let initial_input_barriers: Vec<vk::ImageMemoryBarrier> = input_images
        .iter()
        .map(|image| {
            let mut barrier = initial_color_barrier;
            barrier.dst_access_mask = vk::AccessFlags::TRANSFER_WRITE;
            barrier.image = image.get();
            barrier
        })
        .collect();
    let after_clear_barrier =
        make_memory_barrier(vk::AccessFlags::TRANSFER_WRITE, vk::AccessFlags::COLOR_ATTACHMENT_READ);
    let before_copy_barrier =
        make_memory_barrier(vk::AccessFlags::COLOR_ATTACHMENT_WRITE, vk::AccessFlags::TRANSFER_READ);

    let color_attachment = vk::RenderingAttachmentInfo::builder()
        .image_view(*color_view)
        .image_layout(vk::ImageLayout::GENERAL)
        .resolve_mode(vk::ResolveModeFlags::NONE)
        .load_op(vk::AttachmentLoadOp::CLEAR)
        .store_op(vk::AttachmentStoreOp::STORE)
        .clear_value(vk::ClearValue {
            color: vk::ClearColorValue {
                float32: [0.0, 0.0, 1.0, 0.0],
            },
        })
        .build();
    let mut attachments = vec![color_attachment; INPUTS_COUNT + 1];
    for (attachment, view) in attachments.iter_mut().zip(&input_views) {
        attachment.load_op = vk::AttachmentLoadOp::LOAD;
        attachment.image_view = **view;
    }
    let rendering_flags = if secondary {
        vk::RenderingFlags::CONTENTS_SECONDARY_COMMAND_BUFFERS
    } else {
        vk::RenderingFlags::empty()
    };
    let rendering_info = vk::RenderingInfo::builder()
        .flags(rendering_flags)
        .render_area(scissor)
        .layer_count(1)
        .view_mask(0)
        .color_attachments(&attachments);

    let cmd_pool = make_command_pool(device, context.get_universal_queue_family_index())?;
    let cmd_buffer_owner = allocate_command_buffer(device, *cmd_pool, vk::CommandBufferLevel::PRIMARY)?;
    let cmd_buffer = cmd_buffer_owner.get();
    let secondary_buffer = if secondary {
        Some(allocate_command_buffer(
            device,
            *cmd_pool,
            vk::CommandBufferLevel::SECONDARY,
        )?)
    } else {
        None
    };

    let record_render_pass = |cmd: vk::CommandBuffer| unsafe {
        device.cmd_bind_pipeline(cmd, vk::PipelineBindPoint::GRAPHICS, *pipeline);
        device.cmd_bind_descriptor_sets(
            cmd,
            vk::PipelineBindPoint::GRAPHICS,
            *layout,
            0,
            &[descriptor_set.get()],
            &[] as &[u32],
        );
        device.cmd_draw(cmd, 4, 1, 0, 0);
    };

    if let Some(secondary_buffer) = &secondary_buffer {
        let cmd = secondary_buffer.get();
        begin_secondary_rendering_buffer(
            device,
            cmd,
            std::ptr::null(),
            &attachment_formats,
            vk::Format::UNDEFINED,
            vk::Format::UNDEFINED,
            vk::SampleCountFlags::_1,
        )?;
        record_render_pass(cmd);
        end_command_buffer(device, cmd)?;
    }

    begin_command_buffer(device, cmd_buffer)?;

    unsafe {
        // Transition the layout of the image used as the colour attachment.
        device.cmd_pipeline_barrier(
            cmd_buffer,
            vk::PipelineStageFlags::empty(),
            vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
            vk::DependencyFlags::empty(),
            &[] as &[vk::MemoryBarrier],
            &[] as &[vk::BufferMemoryBarrier],
            &[initial_color_barrier],
        );

        // Transition the layout of the images used as input attachments.
        device.cmd_pipeline_barrier(
            cmd_buffer,
            vk::PipelineStageFlags::empty(),
            vk::PipelineStageFlags::TRANSFER,
            vk::DependencyFlags::empty(),
            &[] as &[vk::MemoryBarrier],
            &[] as &[vk::BufferMemoryBarrier],
            &initial_input_barriers,
        );

        // Clear the input attachments.
        for (image, color) in input_images.iter().zip(&input_colors) {
            device.cmd_clear_color_image(
                cmd_buffer,
                image.get(),
                vk::ImageLayout::GENERAL,
                &vk::ClearColorValue { float32: *color },
                &[isrr],
            );
        }

        // Wait for the clears before loading the inputs.
        device.cmd_pipeline_barrier(
            cmd_buffer,
            vk::PipelineStageFlags::TRANSFER,
            vk::PipelineStageFlags::ALL_GRAPHICS,
            vk::DependencyFlags::empty(),
            &[after_clear_barrier],
            &[] as &[vk::BufferMemoryBarrier],
            &[] as &[vk::ImageMemoryBarrier],
        );

        // Render a full screen quad.
        device.cmd_begin_rendering(cmd_buffer, &rendering_info);
    }
    match &secondary_buffer {
        Some(secondary_buffer) => unsafe { device.cmd_execute_commands(cmd_buffer, &[secondary_buffer.get()]) },
        None => record_render_pass(cmd_buffer),
    }
    let copy_region = vk::BufferImageCopy {
        buffer_offset: 0,
        buffer_row_length: 0,
        buffer_image_height: 0,
        image_subresource: vk::ImageSubresourceLayers {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            mip_level: 0,
            base_array_layer: 0,
            layer_count: 1,
        },
        image_offset: vk::Offset3D { x: 0, y: 0, z: 0 },
        image_extent: extent,
    };
    unsafe {
        device.cmd_end_rendering(cmd_buffer);
        device.cmd_pipeline_barrier(
            cmd_buffer,
            vk::PipelineStageFlags::ALL_GRAPHICS,
            vk::PipelineStageFlags::TRANSFER,
            vk::DependencyFlags::empty(),
            &[before_copy_barrier],
            &[] as &[vk::BufferMemoryBarrier],
            &[] as &[vk::ImageMemoryBarrier],
        );
        device.cmd_copy_image_to_buffer(
            cmd_buffer,
            color_image.get(),
            vk::ImageLayout::GENERAL,
            buffer.get(),
            &[copy_region],
        );
    }
    end_command_buffer(device, cmd_buffer)?;
    submit_commands_and_wait(device, context.get_universal_queue(), cmd_buffer)?;

    let buffer_allocation = buffer.get_allocation();
    invalidate_alloc(device, buffer_allocation)?;
    // SAFETY: the buffer holds the whole image the copy wrote.
    let buffer_bytes =
        unsafe { std::slice::from_raw_parts(buffer_allocation.get_host_ptr().cast_const(), buffer_size) };

    // Check just one fragment, at location (1,1): expect colour (1,1,0,1) while the clear colour was (0,0,1,0).
    let fragment = &buffer_bytes[(4 * IMAGE_SIZE + 4) as usize..][..4];
    if fragment[0] > 253 && fragment[1] > 253 && fragment[2] < 2 && fragment[3] > 253 {
        Ok(TestStatus::pass("Pass"))
    } else {
        Ok(TestStatus::fail("Fail"))
    }
}
