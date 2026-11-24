// SPDX-License-Identifier: Apache-2.0
//
// Derived from VK-GL-CTS:
//   external/vulkancts/modules/vulkan/descriptor_indexing/vktDescriptorSetsIndexingTests.cpp
//   external/vulkancts/modules/vulkan/descriptor_indexing/vktDescriptorSetsIndexingTestsUtils.cpp
// Upstream revision: see hodow_cts/upstream/COMMIT
//
// Copyright (c) 2019 The Khronos Group Inc.
// Licensed under the Apache License, Version 2.0 (see LICENSE at the repo root).
//
// Modifications: rewritten in Rust for hodow_cts. The class hierarchy of `CommonDescriptorInstance` is one `Env` with a match on the
// descriptor type; `IterateCommonVariables` is `Vars`. The GLSL programs are in shaders/manifest/descriptor_indexing_sets.toml (written by
// scripts/gen_descriptor_indexing_sets_manifest.py). The `*_minNonUniform` cases use SPIR-V assembly: `getShaderAsm`, which the generator
// interprets from the vendored C++.
// The tcu pixel accessors the cases need are `Pixels` over the mapped buffer; `tcu::floatThresholdCompare` is a per channel compare.

use vulkanalia::prelude::v1_0::*;
use vulkanalia::vk::InstanceV1_1;

use crate::generated::shaders::descriptor_indexing_sets::ALL_DESCRIPTOR_SETS_CASE;
use crate::tcu::{Random, TestError, TestOutcome, TestStatus};
use crate::vk::VkResultExt;
use crate::vk::builder_util::DescriptorPoolBuilder;
use crate::vk::cmd_util::{begin_command_buffer, end_command_buffer, submit_commands_and_wait};
use crate::vk::image_util::{
    ImageWithMemory, make_image_memory_barrier, make_image_subresource_layers, make_image_subresource_range,
    make_image_view,
};
use crate::vk::mem_util::{MemoryRequirement, flush_alloc, invalidate_alloc};
use crate::vk::obj_util::{
    BufferWithMemory, allocate_command_buffer, make_buffer_create_info, make_buffer_memory_barrier, make_command_pool,
    make_descriptor_set, make_framebuffer,
};
use crate::vk::programs::{BinaryCollection, create_shader_module};
use crate::vk::ref_util::{Unique, UniqueDescriptorSet};
use crate::vkt::tests::draw::util::{DrawPipelineState, clear_value_color, create_draw_pipeline, viewport};
use crate::vkt::{Context, TestCase, TestCaseGroup, TestInstance};

const RESOLUTION: vk::Extent3D = vk::Extent3D {
    width: 64,
    height: 64,
    depth: 1,
};
const SMALL_IMAGE_EXTENT: vk::Extent3D = vk::Extent3D {
    width: 4,
    height: 4,
    depth: 1,
};
const BIG_IMAGE_EXTENT: vk::Extent3D = vk::Extent3D {
    width: 32,
    height: 32,
    depth: 1,
};
const MIN_WORK_GROUP_SIZE: u32 = 2;
const MAX_WORK_GROUP_SIZE: u32 = 128;
const MAX_DESCRIPTORS: u32 = 4200;
const BINDING_TEST_OBJECT: u32 = 0;
const BINDING_ADDITIONAL: u32 = 1;
const BINDING_DESCRIPTOR_ENUMERATOR: u32 = 2;
const COLOR_FORMAT: vk::Format = vk::Format::R32G32B32A32_SFLOAT;
const CLEAR_COLOR: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
/// `sizeof(CommonDescriptorInstance::attributes)`: a vec4, a vec2 and an ivec4.
const ATTRIBUTES_SIZE: usize = 40;
const STORAGE_BUFFER_DATA_SIZE: u32 = 32;
const UNIFORM_BUFFER_DATA_SIZE: u32 = 16;

/// The `rust_type` of the manifest entries: the programs and the `TestCaseParams` of one case.
#[derive(Clone, Copy)]
pub struct DescriptorSetsCase {
    pub name: &'static str,
    pub descriptor_type: u32,
    pub update_after_bind: bool,
    pub calculate_in_loop: bool,
    pub uses_mip_maps: bool,
    pub uses_runtime_array: bool,
    pub lifetime_check: bool,
    pub min_non_uniform: bool,
    pub programs: BinaryCollection,
}

/// `TestParams`
#[derive(Clone, Copy)]
struct Params {
    compute: bool,
    descriptor_type: vk::DescriptorType,
    additional_descriptor_type: Option<vk::DescriptorType>,
    copy_buffers_to_images: bool,
    allow_vertex_storing: bool,
    update_after_bind: bool,
    calculate_in_loop: bool,
    uses_mip_maps: bool,
    uses_runtime_array: bool,
    lifetime_check: bool,
    min_non_uniform: bool,
}

fn descriptor_type_of(case: &DescriptorSetsCase) -> vk::DescriptorType {
    vk::DescriptorType::from_raw(case.descriptor_type as i32)
}

fn performs_writes_in_vertex(descriptor_type: vk::DescriptorType) -> bool {
    matches!(
        descriptor_type,
        vk::DescriptorType::STORAGE_BUFFER
            | vk::DescriptorType::STORAGE_BUFFER_DYNAMIC
            | vk::DescriptorType::STORAGE_TEXEL_BUFFER
    )
}

fn is_dynamic_descriptor(descriptor_type: vk::DescriptorType) -> bool {
    descriptor_type == vk::DescriptorType::UNIFORM_BUFFER_DYNAMIC
        || descriptor_type == vk::DescriptorType::STORAGE_BUFFER_DYNAMIC
}

/// `getMinimalRequiredDescriptorCount`
fn minimal_required_descriptor_count(descriptor_type: vk::DescriptorType) -> u32 {
    match descriptor_type {
        vk::DescriptorType::SAMPLER
        | vk::DescriptorType::COMBINED_IMAGE_SAMPLER
        | vk::DescriptorType::SAMPLED_IMAGE
        | vk::DescriptorType::UNIFORM_TEXEL_BUFFER => 16,
        vk::DescriptorType::STORAGE_IMAGE
        | vk::DescriptorType::STORAGE_TEXEL_BUFFER
        | vk::DescriptorType::STORAGE_BUFFER
        | vk::DescriptorType::STORAGE_BUFFER_DYNAMIC
        | vk::DescriptorType::INPUT_ATTACHMENT => 4,
        _ => 12,
    }
}

/// `ut::generatePrimes`
fn generate_primes(limit: u32) -> Vec<u32> {
    let mut data: Vec<u32> = (0..limit).collect();
    for i in 2..limit {
        if data[i as usize] != 0 {
            let mut j = i * 2;
            while j < limit {
                data[j as usize] = 0;
                j += i;
            }
        }
    }
    data.into_iter().filter(|&value| value >= 2).collect()
}

/// `ut::computeMipMapCount`
fn compute_mip_map_count(extent: vk::Extent3D) -> u32 {
    extent.width.max(extent.height).ilog2() + 1
}

fn texel_size(format: vk::Format) -> u32 {
    if format == vk::Format::R32_UINT { 4 } else { 16 }
}

const ALL_LEVELS: u32 = u32::MAX;

/// `ut::computeImageSize` (the mip level argument is `maxDeUint32` for the sum of all levels)
fn compute_image_size(extent: vk::Extent3D, format: vk::Format, with_mip_maps: bool, level: u32) -> u32 {
    let pixel_size = texel_size(format);
    let mut mip_size = extent.width * extent.height * extent.depth * pixel_size;
    if with_mip_maps {
        let mut mip_idx = 0u32;
        let mut width = extent.width;
        let mut height = extent.height;
        let mip_count = compute_mip_map_count(extent) - 1;
        loop {
            width /= 2;
            height /= 2;
            let tmp_size = width * height * extent.depth * pixel_size;
            if level == mip_idx {
                break;
            } else if level == ALL_LEVELS {
                mip_size += tmp_size;
            } else {
                mip_size = tmp_size;
            }
            mip_idx += 1;
            if mip_idx >= mip_count {
                break;
            }
        }
    }
    mip_size
}

fn align_up(value: u64, alignment: u64) -> u64 {
    value.div_ceil(alignment) * alignment
}

/// `ut::pipelineAccessFromStage` for the stages these cases use
fn pipeline_access_from_stage(stage: vk::PipelineStageFlags, read: bool) -> vk::AccessFlags {
    let (read_access, write_access) = if stage == vk::PipelineStageFlags::TOP_OF_PIPE {
        (vk::AccessFlags::INDIRECT_COMMAND_READ, vk::AccessFlags::empty())
    } else if stage == vk::PipelineStageFlags::COMPUTE_SHADER {
        (vk::AccessFlags::SHADER_READ, vk::AccessFlags::SHADER_WRITE)
    } else if stage == vk::PipelineStageFlags::FRAGMENT_SHADER {
        (
            vk::AccessFlags::UNIFORM_READ | vk::AccessFlags::SHADER_READ | vk::AccessFlags::INPUT_ATTACHMENT_READ,
            vk::AccessFlags::SHADER_READ,
        )
    } else if stage == vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT {
        (
            vk::AccessFlags::COLOR_ATTACHMENT_READ,
            vk::AccessFlags::COLOR_ATTACHMENT_WRITE,
        )
    } else if stage == vk::PipelineStageFlags::HOST {
        (vk::AccessFlags::HOST_READ, vk::AccessFlags::HOST_WRITE)
    } else {
        (vk::AccessFlags::empty(), vk::AccessFlags::empty())
    };
    if read { read_access } else { write_access }
}

/// A `tcu::PixelBufferAccess` over one mip level of an image stored in a mapped buffer: 2D, one of two texel formats.
struct Pixels {
    ptr: *mut u8,
    width: u32,
    height: u32,
    texel_size: usize,
}

impl Pixels {
    fn offset(&self, x: u32, y: u32) -> usize {
        (y as usize * self.width as usize + x as usize) * self.texel_size
    }

    fn write(&self, x: u32, y: u32, bytes: &[u8]) {
        debug_assert_eq!(bytes.len(), self.texel_size);
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), self.ptr.add(self.offset(x, y)), bytes.len()) };
    }

    fn read(&self, x: u32, y: u32) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.ptr.add(self.offset(x, y)), self.texel_size) }
    }

    fn set_vec4(&self, x: u32, y: u32, color: [f32; 4]) {
        let bytes: Vec<u8> = color.iter().flat_map(|c| c.to_ne_bytes()).collect();
        self.write(x, y, &bytes);
    }

    fn set_u32(&self, x: u32, y: u32, value: u32) {
        self.write(x, y, &value.to_ne_bytes());
    }

    fn get_vec4(&self, x: u32, y: u32) -> [f32; 4] {
        let bytes = self.read(x, y);
        let mut color = [0.0f32; 4];
        for (channel, chunk) in color.iter_mut().zip(bytes.chunks_exact(4)) {
            *channel = f32::from_ne_bytes(chunk.try_into().expect("four bytes"));
        }
        color
    }

    fn get_u32(&self, x: u32, y: u32) -> u32 {
        u32::from_ne_bytes(self.read(x, y).try_into().expect("four bytes"))
    }

    fn clear_vec4(&self, color: [f32; 4]) {
        for y in 0..self.height {
            for x in 0..self.width {
                self.set_vec4(x, y, color);
            }
        }
    }

    fn clear_u32(&self, value: u32) {
        for y in 0..self.height {
            for x in 0..self.width {
                self.set_u32(x, y, value);
            }
        }
    }
}

/// `ut::ImageHandleAlloc`
struct ImageAlloc<'a> {
    image: ImageWithMemory<'a>,
    extent: vk::Extent3D,
    format: vk::Format,
    levels: u32,
}

/// `ut::FrameBuffer`
struct FrameBuffer<'a> {
    buffer: Unique<'a, vk::Framebuffer>,
    _view: Unique<'a, vk::ImageView>,
    image: ImageAlloc<'a>,
}

/// The descriptor resources of `IterateCommonVariables`, for the used descriptors and again for the unused ones.
/// The field order is the drop order: views before the images and the buffer they look at.
#[derive(Default)]
struct Resources<'a> {
    buffer_views: Vec<Unique<'a, vk::BufferView>>,
    image_views: Vec<Unique<'a, vk::ImageView>>,
    samplers: Vec<Unique<'a, vk::Sampler>>,
    images: Vec<ImageAlloc<'a>>,
    buffer_infos: Vec<vk::DescriptorBufferInfo>,
    buffer: Option<BufferWithMemory<'a>>,
}

impl Resources<'_> {
    /// `destroyUnusedResources`: the buffer itself stays until the next set replaces it, as upstream's shared pointer does.
    fn destroy_all_but_buffer(&mut self) {
        self.buffer_views.clear();
        self.image_views.clear();
        self.samplers.clear();
        self.images.clear();
        self.buffer_infos.clear();
    }

    fn host_ptr(&self) -> *mut u8 {
        self.buffer
            .as_ref()
            .expect("a descriptors buffer")
            .get_allocation()
            .get_host_ptr()
    }
}

/// `IterateCommonVariables`
#[derive(Default)]
struct Vars<'a> {
    available_descriptor_count: u32,
    valid_descriptor_count: u32,
    vertex_count: u32,
    render_area: vk::Rect2D,
    data_alignment: vk::DeviceSize,
    lower_bound: u32,
    upper_bound: u32,
    vertex_attributes: Option<BufferWithMemory<'a>>,
    frame: Option<FrameBuffer<'a>>,
    used: Resources<'a>,
    unused: Resources<'a>,
    /// `StorageImageInstance::m_buffer`: the buffer behind the index image
    index_buffer: Option<BufferWithMemory<'a>>,
}

/// `DescriptorEnumerator`
struct Enumerator<'a> {
    set: UniqueDescriptorSet<'a>,
    _pool: Unique<'a, vk::DescriptorPool>,
    layout: Unique<'a, vk::DescriptorSetLayout>,
    view: Unique<'a, vk::BufferView>,
    buffer: BufferWithMemory<'a>,
    buffer_size: vk::DeviceSize,
}

/// The handles one pass binds
#[derive(Clone, Copy)]
struct Bound {
    set: vk::DescriptorSet,
    layout: vk::PipelineLayout,
    pipeline: vk::Pipeline,
    enumerator_set: Option<vk::DescriptorSet>,
}

struct Env<'a> {
    context: &'a Context<'a>,
    device: &'a Device,
    program_names: BinaryCollection,
    p: Params,
    color_scheme: [f32; 10],
}

impl<'a> Env<'a> {
    fn new(context: &'a Context<'a>, case: &DescriptorSetsCase) -> Self {
        let descriptor_type = descriptor_type_of(case);
        let vertex_stores = context.get_device_features().vertex_pipeline_stores_and_atomics != vk::FALSE;
        let (compute, additional, copy_buffers_to_images) = match descriptor_type {
            vk::DescriptorType::SAMPLER => (false, Some(vk::DescriptorType::SAMPLED_IMAGE), true),
            vk::DescriptorType::SAMPLED_IMAGE => (false, Some(vk::DescriptorType::SAMPLER), true),
            vk::DescriptorType::COMBINED_IMAGE_SAMPLER | vk::DescriptorType::INPUT_ATTACHMENT => (false, None, true),
            vk::DescriptorType::STORAGE_IMAGE => (true, Some(vk::DescriptorType::STORAGE_IMAGE), true),
            _ => (false, None, false),
        };
        let mut color_scheme = [0.0f32; 10];
        let mut divider = 2.0f32;
        for value in &mut color_scheme {
            *value = 1.0 / divider;
            divider *= 2.0;
        }
        Self {
            context,
            device: context.get_device(),
            program_names: case.programs,
            p: Params {
                compute,
                descriptor_type,
                additional_descriptor_type: additional,
                copy_buffers_to_images,
                allow_vertex_storing: vertex_stores && performs_writes_in_vertex(descriptor_type),
                update_after_bind: case.update_after_bind,
                calculate_in_loop: case.calculate_in_loop,
                uses_mip_maps: case.uses_mip_maps,
                uses_runtime_array: case.uses_runtime_array,
                lifetime_check: case.lifetime_check,
                min_non_uniform: case.min_non_uniform,
            },
            color_scheme,
        }
    }

    fn component(&self, index: u32) -> f32 {
        self.color_scheme[index as usize % self.color_scheme.len()]
    }

    fn bind_point(&self) -> vk::PipelineBindPoint {
        if self.p.compute {
            vk::PipelineBindPoint::COMPUTE
        } else {
            vk::PipelineBindPoint::GRAPHICS
        }
    }

    fn stage_flags(&self) -> vk::ShaderStageFlags {
        if self.p.compute {
            vk::ShaderStageFlags::COMPUTE
        } else {
            vk::ShaderStageFlags::ALL_GRAPHICS
        }
    }

    // ---------------------------------------------------------------------------------------------------------------
    // utilities (vktDescriptorSetsIndexingTestsUtils.cpp)
    // ---------------------------------------------------------------------------------------------------------------

    /// `ut::createBufferAndBind`
    fn create_buffer_and_bind(
        &self,
        usage: vk::BufferUsageFlags,
        desired_size: vk::DeviceSize,
    ) -> Result<(BufferWithMemory<'a>, vk::DeviceSize), TestError> {
        let atom = self
            .context
            .get_device_properties()
            .limits
            .non_coherent_atom_size
            .max(1);
        let rounded_size = align_up(desired_size, atom);
        let buffer = BufferWithMemory::new(
            self.device,
            self.context.get_default_allocator(),
            make_buffer_create_info(rounded_size, usage),
            MemoryRequirement::HOST_VISIBLE,
        )?;
        Ok((buffer, rounded_size))
    }

    /// `ut::createImageAndBind`
    fn create_image_and_bind(
        &self,
        format: vk::Format,
        extent: vk::Extent3D,
        with_mip_maps: bool,
    ) -> Result<ImageAlloc<'a>, TestError> {
        let levels = if with_mip_maps {
            compute_mip_map_count(extent)
        } else {
            1
        };
        let usage = vk::ImageUsageFlags::COLOR_ATTACHMENT
            | vk::ImageUsageFlags::TRANSFER_SRC
            | vk::ImageUsageFlags::TRANSFER_DST
            | vk::ImageUsageFlags::SAMPLED
            | vk::ImageUsageFlags::STORAGE
            | vk::ImageUsageFlags::INPUT_ATTACHMENT;
        let info = vk::ImageCreateInfo::builder()
            .image_type(vk::ImageType::_2D)
            .format(format)
            .extent(extent)
            .mip_levels(levels)
            .array_layers(1)
            .samples(vk::SampleCountFlags::_1)
            .tiling(vk::ImageTiling::OPTIMAL)
            .usage(usage)
            .sharing_mode(vk::SharingMode::EXCLUSIVE)
            .initial_layout(vk::ImageLayout::UNDEFINED)
            .build();
        let image = ImageWithMemory::new(
            self.device,
            self.context.get_default_allocator(),
            info,
            MemoryRequirement::ANY,
        )?;
        Ok(ImageAlloc {
            image,
            extent,
            format,
            levels,
        })
    }

    /// `ut::createFrameBuffer`
    fn create_frame_buffer(
        &self,
        render_pass: vk::RenderPass,
        additional_attachments: &[vk::ImageView],
    ) -> Result<FrameBuffer<'a>, TestError> {
        let image = self.create_image_and_bind(COLOR_FORMAT, RESOLUTION, false)?;
        let view = make_image_view(
            self.device,
            image.image.get(),
            vk::ImageViewType::_2D,
            COLOR_FORMAT,
            make_image_subresource_range(vk::ImageAspectFlags::COLOR, 0, 1, 0, 1),
        )?;
        let mut attachments = vec![view.get()];
        attachments.extend_from_slice(additional_attachments);
        let buffer = make_framebuffer(
            self.device,
            render_pass,
            &attachments,
            RESOLUTION.width,
            RESOLUTION.height,
            1,
        )?;
        Ok(FrameBuffer {
            buffer,
            _view: view,
            image,
        })
    }

    /// `ut::createVertices` as the interleaved vertex attributes of `createVertexAttributeBuffer`
    fn create_vertex_attribute_buffer(
        &self,
        available_descriptor_count: u32,
    ) -> Result<BufferWithMemory<'a>, TestError> {
        let width = RESOLUTION.width;
        let height = RESOLUTION.height;
        let invocation_count = (width * height) as usize;
        let x_step = 2.0f32 / width as f32;
        let y_step = 2.0f32 / height as f32;
        let x_start = -1.0f32 + x_step / 2.0;
        let y_start = -1.0f32 + y_step / 2.0;

        let primes = generate_primes(available_descriptor_count);
        let prime_count = primes.len();

        let mut index_y = vec![0i32; invocation_count];
        for &prime in &primes {
            index_y[prime as usize] = prime as i32;
        }

        let mut data = Vec::with_capacity(invocation_count * ATTRIBUTES_SIZE);
        let mut y = y_start;
        for row in 0..height {
            let mut x = x_start;
            for col in 0..width {
                let inv_idx = (row * width + col) as usize;
                let position = [x, y, 1.0f32, 1.0f32];
                let normal_pos = [(x + 1.0) / 2.0, (y + 1.0) / 2.0];
                let index = [primes[inv_idx % prime_count] as i32, index_y[inv_idx], 0i32, 0i32];
                for value in position.iter().chain(normal_pos.iter()) {
                    data.extend_from_slice(&value.to_ne_bytes());
                }
                for value in index {
                    data.extend_from_slice(&value.to_ne_bytes());
                }
                x += x_step;
            }
            y += y_step;
        }

        let (buffer, device_size) =
            self.create_buffer_and_bind(vk::BufferUsageFlags::VERTEX_BUFFER, data.len() as u64)?;
        let alloc = buffer.get_allocation();
        unsafe {
            std::ptr::copy_nonoverlapping(
                data.as_ptr(),
                alloc.get_host_ptr(),
                (device_size as usize).min(data.len()),
            )
        };
        flush_alloc(self.device, alloc)?;
        Ok(buffer)
    }

    // ---------------------------------------------------------------------------------------------------------------
    // CommonDescriptorInstance
    // ---------------------------------------------------------------------------------------------------------------

    /// `DeviceProperties::computeMaxPerStageDescriptorCount` capped as `computeAvailableDescriptorCount` does
    fn compute_available_descriptor_count(&self, reserve_uniform_texel_buffer: bool) -> u32 {
        let vertex_count = RESOLUTION.width * RESOLUTION.height;
        let instance = self.context.get_instance();
        let mut indexing_properties = vk::PhysicalDeviceDescriptorIndexingProperties::default();
        {
            let mut properties2 = vk::PhysicalDeviceProperties2::builder().push_next(&mut indexing_properties);
            unsafe { instance.get_physical_device_properties2(self.context.get_physical_device(), &mut properties2) };
        }
        let limits = &self.context.get_device_properties().limits;
        let ip = &indexing_properties;

        let reserved = u32::from(reserve_uniform_texel_buffer);
        let resources = limits.max_per_stage_resources.saturating_sub(reserved);
        let (
            samplers,
            uniform_buffers,
            uniform_buffers_dynamic,
            storage_buffers,
            storage_buffers_dynamic,
            sampled_images,
            storage_images,
            input_attachments,
        ) = if self.p.update_after_bind {
            (
                ip.max_per_stage_descriptor_update_after_bind_samplers
                    .min(ip.max_descriptor_set_update_after_bind_samplers),
                ip.max_per_stage_descriptor_update_after_bind_uniform_buffers
                    .min(ip.max_descriptor_set_update_after_bind_uniform_buffers),
                ip.max_per_stage_descriptor_update_after_bind_uniform_buffers
                    .min(ip.max_descriptor_set_update_after_bind_uniform_buffers_dynamic),
                ip.max_per_stage_descriptor_update_after_bind_storage_buffers
                    .min(ip.max_descriptor_set_update_after_bind_storage_buffers),
                ip.max_per_stage_descriptor_update_after_bind_storage_buffers
                    .min(ip.max_descriptor_set_update_after_bind_storage_buffers_dynamic),
                ip.max_per_stage_descriptor_update_after_bind_sampled_images
                    .min(ip.max_descriptor_set_update_after_bind_sampled_images),
                ip.max_per_stage_descriptor_update_after_bind_storage_images
                    .min(ip.max_descriptor_set_update_after_bind_storage_images),
                ip.max_per_stage_descriptor_update_after_bind_input_attachments
                    .min(ip.max_descriptor_set_update_after_bind_input_attachments),
            )
        } else {
            (
                limits
                    .max_per_stage_descriptor_samplers
                    .min(limits.max_descriptor_set_samplers),
                limits
                    .max_per_stage_descriptor_uniform_buffers
                    .min(limits.max_descriptor_set_uniform_buffers),
                limits
                    .max_per_stage_descriptor_uniform_buffers
                    .min(limits.max_descriptor_set_uniform_buffers_dynamic),
                limits
                    .max_per_stage_descriptor_storage_buffers
                    .min(limits.max_descriptor_set_storage_buffers),
                limits
                    .max_per_stage_descriptor_storage_buffers
                    .min(limits.max_descriptor_set_storage_buffers_dynamic),
                limits
                    .max_per_stage_descriptor_sampled_images
                    .saturating_sub(reserved)
                    .min(limits.max_descriptor_set_sampled_images.saturating_sub(reserved)),
                limits
                    .max_per_stage_descriptor_storage_images
                    .min(limits.max_descriptor_set_storage_images),
                limits
                    .max_per_stage_descriptor_input_attachments
                    .saturating_sub(1)
                    .min(limits.max_descriptor_set_input_attachments.saturating_sub(1)),
            )
        };
        let samplers = samplers.min(4096);
        let uniform_buffers = uniform_buffers.min(16);
        let uniform_buffers_dynamic = uniform_buffers_dynamic.min(16);
        let storage_buffers = storage_buffers.min(8192);
        let storage_buffers_dynamic = storage_buffers_dynamic.min(8192);
        let sampled_images = sampled_images.min(8192);
        let storage_images = storage_images.min(8192);
        let input_attachments = input_attachments.min(16);

        let on_device = match self.p.descriptor_type {
            vk::DescriptorType::SAMPLER => samplers,
            vk::DescriptorType::COMBINED_IMAGE_SAMPLER => resources.min(samplers.min(sampled_images)),
            vk::DescriptorType::SAMPLED_IMAGE | vk::DescriptorType::UNIFORM_TEXEL_BUFFER => {
                resources.min(sampled_images)
            }
            vk::DescriptorType::STORAGE_IMAGE | vk::DescriptorType::STORAGE_TEXEL_BUFFER => {
                resources.min(storage_images)
            }
            vk::DescriptorType::UNIFORM_BUFFER => resources.min(uniform_buffers),
            vk::DescriptorType::STORAGE_BUFFER => resources.min(storage_buffers),
            vk::DescriptorType::UNIFORM_BUFFER_DYNAMIC => resources.min(uniform_buffers_dynamic),
            vk::DescriptorType::STORAGE_BUFFER_DYNAMIC => resources.min(storage_buffers_dynamic),
            _ => resources.min(input_attachments),
        };
        vertex_count.min(on_device).min(MAX_DESCRIPTORS)
    }

    /// `createDescriptorSetLayout`; the second value is the descriptor count of the array
    fn create_descriptor_set_layout(&self) -> Result<(Unique<'a, vk::DescriptorSetLayout>, u32), TestError> {
        let p = &self.p;
        let descriptor_count = if p.uses_runtime_array {
            self.compute_available_descriptor_count(p.calculate_in_loop)
        } else {
            minimal_required_descriptor_count(p.descriptor_type)
        };
        let binding_stage_flags = if p.descriptor_type == vk::DescriptorType::INPUT_ATTACHMENT {
            vk::ShaderStageFlags::FRAGMENT
        } else {
            self.stage_flags()
        };
        let mut bindings = vec![vk::DescriptorSetLayoutBinding {
            binding: BINDING_TEST_OBJECT,
            descriptor_type: p.descriptor_type,
            descriptor_count,
            stage_flags: binding_stage_flags,
            immutable_samplers: std::ptr::null(),
        }];
        if let Some(additional) = p.additional_descriptor_type {
            bindings.push(vk::DescriptorSetLayoutBinding {
                binding: BINDING_ADDITIONAL,
                descriptor_type: additional,
                descriptor_count: 1,
                stage_flags: binding_stage_flags,
                immutable_samplers: std::ptr::null(),
            });
        }
        let after_bind = if p.update_after_bind {
            vk::DescriptorBindingFlags::UPDATE_AFTER_BIND
        } else {
            vk::DescriptorBindingFlags::empty()
        };
        let binding_flags = [
            vk::DescriptorBindingFlags::PARTIALLY_BOUND | after_bind,
            vk::DescriptorBindingFlags::PARTIALLY_BOUND | after_bind,
        ];
        let mut binding_flags_info =
            vk::DescriptorSetLayoutBindingFlagsCreateInfo::builder().binding_flags(&binding_flags[..bindings.len()]);
        let layout_flags = if p.update_after_bind {
            vk::DescriptorSetLayoutCreateFlags::UPDATE_AFTER_BIND_POOL
        } else {
            vk::DescriptorSetLayoutCreateFlags::empty()
        };
        let layout_info = vk::DescriptorSetLayoutCreateInfo::builder()
            .flags(layout_flags)
            .bindings(&bindings)
            .push_next(&mut binding_flags_info);
        let layout = unsafe { self.device.create_descriptor_set_layout(&layout_info, None) }
            .vk_check("vkCreateDescriptorSetLayout")?;
        Ok((Unique::new(self.device, layout), descriptor_count))
    }

    /// `createDescriptorPool`
    fn create_descriptor_pool(&self, descriptor_count: u32) -> Result<Unique<'a, vk::DescriptorPool>, TestError> {
        let mut flags = vk::DescriptorPoolCreateFlags::FREE_DESCRIPTOR_SET;
        if self.p.update_after_bind {
            flags |= vk::DescriptorPoolCreateFlags::UPDATE_AFTER_BIND;
        }
        let mut builder = DescriptorPoolBuilder::new().add_type(self.p.descriptor_type, descriptor_count);
        if let Some(additional) = self.p.additional_descriptor_type {
            builder = builder.add_type(additional, 1);
        }
        builder.build(self.device, flags, 1)
    }

    /// `DescriptorEnumerator::init`
    fn init_enumerator(&self, vertex_count: u32, available_descriptor_count: u32) -> Result<Enumerator<'a>, TestError> {
        let device = self.device;
        let primes = generate_primes(available_descriptor_count);
        let prime_count = primes.len() as u32;
        let data_size = vertex_count as u64 * 16;

        let (buffer, buffer_size) =
            self.create_buffer_and_bind(vk::BufferUsageFlags::UNIFORM_TEXEL_BUFFER, data_size)?;
        let mut data = Vec::with_capacity(data_size as usize);
        for idx in 0..vertex_count {
            let texel = [(primes[(idx % prime_count) as usize]) as i32, idx as i32, 0i32, 0i32];
            for value in texel {
                data.extend_from_slice(&value.to_ne_bytes());
            }
        }
        let alloc = buffer.get_allocation();
        unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), alloc.get_host_ptr(), data.len()) };
        flush_alloc(device, alloc)?;

        let view_info = vk::BufferViewCreateInfo::builder()
            .buffer(buffer.get())
            .format(vk::Format::R32G32B32A32_SINT)
            .offset(0)
            .range(buffer_size);
        let view = Unique::new(
            device,
            unsafe { device.create_buffer_view(&view_info, None) }.vk_check("vkCreateBufferView")?,
        );

        let bindings = [vk::DescriptorSetLayoutBinding {
            binding: BINDING_DESCRIPTOR_ENUMERATOR,
            descriptor_type: vk::DescriptorType::UNIFORM_TEXEL_BUFFER,
            descriptor_count: 1,
            stage_flags: vk::ShaderStageFlags::ALL,
            immutable_samplers: std::ptr::null(),
        }];
        let layout_info = vk::DescriptorSetLayoutCreateInfo::builder().bindings(&bindings);
        let layout = Unique::new(
            device,
            unsafe { device.create_descriptor_set_layout(&layout_info, None) }
                .vk_check("vkCreateDescriptorSetLayout")?,
        );
        let pool = DescriptorPoolBuilder::new()
            .add_type(vk::DescriptorType::UNIFORM_TEXEL_BUFFER, 1)
            .build(device, vk::DescriptorPoolCreateFlags::FREE_DESCRIPTOR_SET, 1)?;
        let set = make_descriptor_set(device, *pool, *layout)?;
        Ok(Enumerator {
            set,
            _pool: pool,
            layout,
            view,
            buffer,
            buffer_size,
        })
    }

    /// `DescriptorEnumerator::update`
    fn update_enumerator(&self, enumerator: &Enumerator<'_>) {
        let buffer_info = vk::DescriptorBufferInfo {
            buffer: enumerator.buffer.get(),
            offset: 0,
            range: enumerator.buffer_size,
        };
        self.write_descriptor(
            enumerator.set.get(),
            BINDING_DESCRIPTOR_ENUMERATOR,
            0,
            vk::DescriptorType::UNIFORM_TEXEL_BUFFER,
            None,
            Some(&buffer_info),
            Some(&*enumerator.view),
        );
    }

    /// One `vkUpdateDescriptorSets` of a single descriptor
    #[allow(clippy::too_many_arguments)]
    fn write_descriptor(
        &self,
        set: vk::DescriptorSet,
        binding: u32,
        element: u32,
        descriptor_type: vk::DescriptorType,
        image_info: Option<&vk::DescriptorImageInfo>,
        buffer_info: Option<&vk::DescriptorBufferInfo>,
        texel_buffer_view: Option<&vk::BufferView>,
    ) {
        let write = vk::WriteDescriptorSet {
            s_type: vk::StructureType::WRITE_DESCRIPTOR_SET,
            next: std::ptr::null(),
            dst_set: set,
            dst_binding: binding,
            dst_array_element: element,
            descriptor_count: 1,
            descriptor_type,
            image_info: image_info.map_or(std::ptr::null(), std::ptr::from_ref),
            buffer_info: buffer_info.map_or(std::ptr::null(), std::ptr::from_ref),
            texel_buffer_view: texel_buffer_view.map_or(std::ptr::null(), std::ptr::from_ref),
        };
        unsafe {
            self.device
                .update_descriptor_sets(&[write], &[] as &[vk::CopyDescriptorSet])
        };
    }

    /// `createPipelineLayout`
    fn create_pipeline_layout(
        &self,
        set_layouts: &[vk::DescriptorSetLayout],
    ) -> Result<Unique<'a, vk::PipelineLayout>, TestError> {
        let range = [vk::PushConstantRange {
            stage_flags: self.stage_flags(),
            offset: 0,
            size: 8,
        }];
        let ranges: &[vk::PushConstantRange] = if self.p.calculate_in_loop { &range } else { &[] };
        crate::vk::obj_util::make_pipeline_layout_with_push_constants(self.device, set_layouts, ranges)
    }

    /// `createRenderPass`: the load-op variant of `makeRenderPass` for most types, input attachments build their own
    fn create_render_pass(&self, v: &Vars<'a>) -> Result<Option<Unique<'a, vk::RenderPass>>, TestError> {
        if self.p.compute {
            return Ok(None);
        }
        let device = self.device;
        let mut attachments = Vec::new();
        let mut input_refs: Vec<vk::AttachmentReference> = Vec::new();
        let color_load_op = if self.p.descriptor_type == vk::DescriptorType::INPUT_ATTACHMENT {
            vk::AttachmentLoadOp::CLEAR
        } else {
            vk::AttachmentLoadOp::LOAD
        };
        attachments.push(
            vk::AttachmentDescription::builder()
                .format(COLOR_FORMAT)
                .samples(vk::SampleCountFlags::_1)
                .load_op(color_load_op)
                .store_op(vk::AttachmentStoreOp::STORE)
                .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
                .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
                .initial_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
                .final_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
                .build(),
        );
        let color_refs = [vk::AttachmentReference {
            attachment: 0,
            layout: vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
        }];

        if self.p.descriptor_type == vk::DescriptorType::INPUT_ATTACHMENT {
            let primes = generate_primes(v.available_descriptor_count);
            for input_idx in 0..v.used.image_views.len() {
                // primes holds the indices of input attachments for shader binding 0 which has input_attachment_index=1
                let next_input_attachment_index = primes[input_idx] as usize + 1;
                while input_refs.len() < next_input_attachment_index {
                    input_refs.push(vk::AttachmentReference {
                        attachment: vk::ATTACHMENT_UNUSED,
                        layout: vk::ImageLayout::GENERAL,
                    });
                }
                attachments.push(
                    vk::AttachmentDescription::builder()
                        .flags(vk::AttachmentDescriptionFlags::MAY_ALIAS)
                        .format(v.used.images[input_idx].format)
                        .samples(vk::SampleCountFlags::_1)
                        .load_op(vk::AttachmentLoadOp::LOAD)
                        .store_op(vk::AttachmentStoreOp::STORE)
                        .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
                        .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
                        .initial_layout(vk::ImageLayout::GENERAL)
                        .final_layout(vk::ImageLayout::GENERAL)
                        .build(),
                );
                input_refs.push(vk::AttachmentReference {
                    attachment: input_idx as u32 + 1,
                    layout: vk::ImageLayout::GENERAL,
                });
            }
        }

        let subpasses = [vk::SubpassDescription::builder()
            .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
            .input_attachments(&input_refs)
            .color_attachments(&color_refs)
            .build()];
        let info = vk::RenderPassCreateInfo::builder()
            .attachments(&attachments)
            .subpasses(&subpasses);
        let render_pass = unsafe { device.create_render_pass(&info, None) }.vk_check("vkCreateRenderPass")?;
        Ok(Some(Unique::new(device, render_pass)))
    }

    /// `createPipeline`: the compute pipeline with the work group size as specialization constants, or the point list pipeline
    fn create_pipeline(
        &self,
        layout: vk::PipelineLayout,
        render_pass: vk::RenderPass,
    ) -> Result<Unique<'a, vk::Pipeline>, TestError> {
        let device = self.device;
        let binaries = self.program_names;
        if self.p.compute {
            let module = create_shader_module(device, binaries.get("comp")?)?;
            let work_group_size = [
                (if self.p.calculate_in_loop {
                    MAX_WORK_GROUP_SIZE
                } else {
                    MIN_WORK_GROUP_SIZE
                }) as i32,
                1i32,
                1i32,
            ];
            let data: Vec<u8> = work_group_size.iter().flat_map(|value| value.to_ne_bytes()).collect();
            let entries = [0u32, 1, 2].map(|id| vk::SpecializationMapEntry {
                constant_id: id,
                offset: id * 4,
                size: 4,
            });
            let specialization = vk::SpecializationInfo {
                map_entry_count: entries.len() as u32,
                map_entries: entries.as_ptr(),
                data_size: data.len(),
                data: data.as_ptr().cast(),
            };
            let entry_point = b"main\0";
            let stage = vk::PipelineShaderStageCreateInfo {
                s_type: vk::StructureType::PIPELINE_SHADER_STAGE_CREATE_INFO,
                next: std::ptr::null(),
                flags: vk::PipelineShaderStageCreateFlags::empty(),
                stage: vk::ShaderStageFlags::COMPUTE,
                module: *module,
                name: entry_point.as_ptr().cast(),
                specialization_info: &specialization,
            };
            let create_info = vk::ComputePipelineCreateInfo {
                s_type: vk::StructureType::COMPUTE_PIPELINE_CREATE_INFO,
                next: std::ptr::null(),
                flags: vk::PipelineCreateFlags::empty(),
                stage,
                layout,
                base_pipeline_handle: vk::Pipeline::null(),
                base_pipeline_index: -1,
            };
            let pipelines = unsafe { device.create_compute_pipelines(vk::PipelineCache::null(), &[create_info], None) }
                .map_err(|e| TestError::InternalError(format!("vkCreateComputePipelines returned {e:?}")))?;
            return Ok(Unique::new(device, pipelines.0[0]));
        }

        let vertex_name = if self.p.allow_vertex_storing {
            "vert_writes"
        } else {
            "vert"
        };
        let vertex_module = create_shader_module(device, binaries.get(vertex_name)?)?;
        let fragment_name = if self.p.allow_vertex_storing && binaries.contains("frag_writes") {
            "frag_writes"
        } else {
            "frag"
        };
        let fragment_module = create_shader_module(device, binaries.get(fragment_name)?)?;
        let mut state = DrawPipelineState::new(vk::PrimitiveTopology::POINT_LIST);
        state.bindings = vec![vk::VertexInputBindingDescription {
            binding: 0,
            stride: ATTRIBUTES_SIZE as u32,
            input_rate: vk::VertexInputRate::VERTEX,
        }];
        state.attributes = vec![
            vk::VertexInputAttributeDescription {
                location: 0,
                binding: 0,
                format: vk::Format::R32G32B32A32_SFLOAT,
                offset: 0,
            },
            vk::VertexInputAttributeDescription {
                location: 1,
                binding: 0,
                format: vk::Format::R32G32_SFLOAT,
                offset: 16,
            },
            vk::VertexInputAttributeDescription {
                location: 2,
                binding: 0,
                format: vk::Format::R32G32B32A32_SINT,
                offset: 24,
            },
        ];
        state.viewports = vec![viewport(
            0.0,
            0.0,
            RESOLUTION.width as f32,
            RESOLUTION.height as f32,
            0.0,
            1.0,
        )];
        state.viewport_count = 1;
        state.dynamic_states = vec![vk::DynamicState::SCISSOR];
        create_draw_pipeline(
            device,
            layout,
            render_pass,
            &[
                (vk::ShaderStageFlags::VERTEX, *vertex_module),
                (vk::ShaderStageFlags::FRAGMENT, *fragment_module),
            ],
            &state,
        )
    }

    /// `createBuffers`: one buffer cut into chunks that hold an element of `element_size`
    fn create_buffers(
        &self,
        infos: &mut Vec<vk::DescriptorBufferInfo>,
        buffer: &mut Option<BufferWithMemory<'a>>,
        element_count: u32,
        element_size: u32,
        alignment: u32,
        usage: vk::BufferUsageFlags,
    ) -> Result<vk::DeviceSize, TestError> {
        let rounded_size = align_up(u64::from(element_size), u64::from(alignment.max(1)));
        let (new_buffer, buffer_size) = self.create_buffer_and_bind(usage, rounded_size * u64::from(element_count))?;
        for element_idx in 0..element_count {
            infos.push(vk::DescriptorBufferInfo {
                buffer: new_buffer.get(),
                offset: u64::from(element_idx) * rounded_size,
                range: u64::from(element_size),
            });
        }
        *buffer = Some(new_buffer);
        Ok(buffer_size)
    }

    /// `createImages`
    #[allow(clippy::too_many_arguments)]
    fn create_images(
        &self,
        images: &mut Vec<ImageAlloc<'a>>,
        infos: &mut Vec<vk::DescriptorBufferInfo>,
        buffer: &mut Option<BufferWithMemory<'a>>,
        buffer_usage: vk::BufferUsageFlags,
        extent: vk::Extent3D,
        format: vk::Format,
        image_count: u32,
        with_mip_maps: bool,
    ) -> Result<(), TestError> {
        let image_size = compute_image_size(extent, format, with_mip_maps, ALL_LEVELS);
        self.create_buffers(infos, buffer, image_count, image_size, 16, buffer_usage)?;
        for _ in 0..image_count {
            images.push(self.create_image_and_bind(format, extent, with_mip_maps)?);
        }
        Ok(())
    }

    /// `createBuffersViews`
    fn create_buffers_views(
        &self,
        views: &mut Vec<Unique<'a, vk::BufferView>>,
        infos: &[vk::DescriptorBufferInfo],
        format: vk::Format,
    ) -> Result<(), TestError> {
        for info in infos {
            let view_info = vk::BufferViewCreateInfo::builder()
                .buffer(info.buffer)
                .format(format)
                .offset(info.offset)
                .range(info.range);
            let view = unsafe { self.device.create_buffer_view(&view_info, None) }.vk_check("vkCreateBufferView")?;
            views.push(Unique::new(self.device, view));
        }
        Ok(())
    }

    /// `createImagesViews`
    fn create_images_views(
        &self,
        views: &mut Vec<Unique<'a, vk::ImageView>>,
        images: &[ImageAlloc<'a>],
        format: vk::Format,
    ) -> Result<(), TestError> {
        for image in images {
            views.push(make_image_view(
                self.device,
                image.image.get(),
                vk::ImageViewType::_2D,
                format,
                make_image_subresource_range(vk::ImageAspectFlags::COLOR, 0, image.levels, 0, 1),
            )?);
        }
        Ok(())
    }

    /// `getPixelAccess`
    fn pixel_access(
        &self,
        buffer: &BufferWithMemory<'_>,
        infos: &[vk::DescriptorBufferInfo],
        image_index: usize,
        extent: vk::Extent3D,
        format: vk::Format,
        mip_level: u32,
    ) -> Pixels {
        let mut mip_offset = 0u32;
        for level in 0..mip_level {
            mip_offset += compute_image_size(extent, format, true, level);
        }
        let offset = infos[image_index].offset as usize + mip_offset as usize;
        Pixels {
            ptr: unsafe { buffer.get_allocation().get_host_ptr().add(offset) },
            width: extent.width >> mip_level,
            height: extent.height >> mip_level,
            texel_size: texel_size(format) as usize,
        }
    }

    fn sampler_info(&self, filter: vk::Filter, with_mip_maps: bool) -> vk::SamplerCreateInfo {
        vk::SamplerCreateInfo::builder()
            .mag_filter(filter)
            .min_filter(filter)
            .mipmap_mode(vk::SamplerMipmapMode::NEAREST)
            .address_mode_u(vk::SamplerAddressMode::CLAMP_TO_BORDER)
            .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_BORDER)
            .address_mode_w(vk::SamplerAddressMode::CLAMP_TO_BORDER)
            .mip_lod_bias(0.0)
            .anisotropy_enable(false)
            .max_anisotropy(1.0)
            .compare_enable(false)
            .compare_op(vk::CompareOp::ALWAYS)
            .min_lod(0.0)
            .max_lod(if with_mip_maps { 1000.0 } else { 0.25 })
            .border_color(vk::BorderColor::FLOAT_TRANSPARENT_BLACK)
            .unnormalized_coordinates(false)
            .build()
    }

    /// `vk::createSampler` of `vk::mapSampler`: CLAMP_TO_BORDER, a nearest filter (linear with mip maps for the unused descriptors)
    fn create_sampler(&self, linear: bool) -> Result<Unique<'a, vk::Sampler>, TestError> {
        let filter = if linear {
            vk::Filter::LINEAR
        } else {
            vk::Filter::NEAREST
        };
        let info = self.sampler_info(filter, self.p.uses_mip_maps);
        let sampler = unsafe { self.device.create_sampler(&info, None) }.vk_check("vkCreateSampler")?;
        Ok(Unique::new(self.device, sampler))
    }

    /// The image extent of the sampled image and combined image sampler cases
    fn image_extent(&self) -> vk::Extent3D {
        if self.p.uses_mip_maps {
            BIG_IMAGE_EXTENT
        } else {
            SMALL_IMAGE_EXTENT
        }
    }

    /// `createAndPopulateDescriptors` of every instance class
    fn populate_descriptors(&self, v: &mut Vars<'a>) -> Result<(), TestError> {
        let p = &self.p;
        let valid = v.valid_descriptor_count;
        let limits = &self.context.get_device_properties().limits;
        match p.descriptor_type {
            vk::DescriptorType::STORAGE_BUFFER | vk::DescriptorType::STORAGE_BUFFER_DYNAMIC => {
                let vertex_stores = self.context.get_device_features().vertex_pipeline_stores_and_atomics != vk::FALSE;
                let alignment = limits.min_storage_buffer_offset_alignment as u32;
                self.create_buffers(
                    &mut v.used.buffer_infos,
                    &mut v.used.buffer,
                    valid,
                    STORAGE_BUFFER_DATA_SIZE,
                    alignment,
                    vk::BufferUsageFlags::STORAGE_BUFFER,
                )?;
                let base = v.used.host_ptr();
                for (info_idx, info) in v.used.buffer_infos.iter().enumerate() {
                    let component = self.component(info_idx as u32);
                    let color = [component, component, component, 1.0f32];
                    let cnew = if vertex_stores { CLEAR_COLOR } else { color };
                    let bytes: Vec<u8> = cnew.iter().chain(color.iter()).flat_map(|c| c.to_ne_bytes()).collect();
                    unsafe {
                        std::ptr::copy_nonoverlapping(bytes.as_ptr(), base.add(info.offset as usize), bytes.len());
                    }
                }
                flush_alloc(self.device, v.used.buffer.as_ref().expect("a buffer").get_allocation())?;
                v.data_alignment = align_up(u64::from(STORAGE_BUFFER_DATA_SIZE), u64::from(alignment.max(1)));
            }
            vk::DescriptorType::UNIFORM_BUFFER | vk::DescriptorType::UNIFORM_BUFFER_DYNAMIC => {
                let alignment = limits.min_uniform_buffer_offset_alignment as u32;
                self.create_buffers(
                    &mut v.used.buffer_infos,
                    &mut v.used.buffer,
                    valid,
                    UNIFORM_BUFFER_DATA_SIZE,
                    alignment,
                    vk::BufferUsageFlags::UNIFORM_BUFFER,
                )?;
                let base = v.used.host_ptr();
                for (info_idx, info) in v.used.buffer_infos.iter().enumerate() {
                    let component = self.component(info_idx as u32);
                    let bytes: Vec<u8> = [component, component, component, 1.0f32]
                        .iter()
                        .flat_map(|c| c.to_ne_bytes())
                        .collect();
                    unsafe {
                        std::ptr::copy_nonoverlapping(bytes.as_ptr(), base.add(info.offset as usize), bytes.len());
                    }
                }
                flush_alloc(self.device, v.used.buffer.as_ref().expect("a buffer").get_allocation())?;
                v.data_alignment = align_up(u64::from(UNIFORM_BUFFER_DATA_SIZE), u64::from(alignment.max(1)));
            }
            vk::DescriptorType::STORAGE_TEXEL_BUFFER | vk::DescriptorType::UNIFORM_TEXEL_BUFFER => {
                let storage = p.descriptor_type == vk::DescriptorType::STORAGE_TEXEL_BUFFER;
                let usage = if storage {
                    vk::BufferUsageFlags::STORAGE_TEXEL_BUFFER
                } else {
                    vk::BufferUsageFlags::UNIFORM_TEXEL_BUFFER
                };
                let image_size = compute_image_size(SMALL_IMAGE_EXTENT, COLOR_FORMAT, false, ALL_LEVELS);
                self.create_buffers(
                    &mut v.used.buffer_infos,
                    &mut v.used.buffer,
                    valid,
                    image_size,
                    16,
                    usage,
                )?;
                self.create_buffers_views(&mut v.used.buffer_views, &v.used.buffer_infos, COLOR_FORMAT)?;
                let buffer = v.used.buffer.as_ref().expect("a buffer");
                for image_idx in 0..valid as usize {
                    let component = self.component(image_idx as u32);
                    let color = [component, component, component, 1.0f32];
                    let pixels = self.pixel_access(
                        buffer,
                        &v.used.buffer_infos,
                        image_idx,
                        SMALL_IMAGE_EXTENT,
                        COLOR_FORMAT,
                        0,
                    );
                    if storage {
                        pixels.clear_vec4(CLEAR_COLOR);
                        pixels.set_vec4(0, 0, color);
                    } else {
                        pixels.clear_vec4(color);
                    }
                }
                flush_alloc(self.device, buffer.get_allocation())?;
            }
            vk::DescriptorType::INPUT_ATTACHMENT => {
                self.create_images(
                    &mut v.used.images,
                    &mut v.used.buffer_infos,
                    &mut v.used.buffer,
                    vk::BufferUsageFlags::TRANSFER_SRC,
                    RESOLUTION,
                    COLOR_FORMAT,
                    valid,
                    false,
                )?;
                self.create_images_views(&mut v.used.image_views, &v.used.images, COLOR_FORMAT)?;
                let buffer = v.used.buffer.as_ref().expect("a buffer");
                for descriptor_idx in 0..valid as usize {
                    let component = self.component(descriptor_idx as u32);
                    self.pixel_access(
                        buffer,
                        &v.used.buffer_infos,
                        descriptor_idx,
                        RESOLUTION,
                        COLOR_FORMAT,
                        0,
                    )
                    .clear_vec4([component, component, component, 1.0]);
                }
                flush_alloc(self.device, buffer.get_allocation())?;
            }
            vk::DescriptorType::SAMPLER => {
                let mut image_extent = RESOLUTION;
                if p.uses_mip_maps {
                    image_extent.width *= 2;
                    image_extent.height *= 2;
                }
                self.create_images(
                    &mut v.used.images,
                    &mut v.used.buffer_infos,
                    &mut v.used.buffer,
                    vk::BufferUsageFlags::TRANSFER_SRC,
                    image_extent,
                    COLOR_FORMAT,
                    1,
                    p.uses_mip_maps,
                )?;
                self.create_images_views(&mut v.used.image_views, &v.used.images, COLOR_FORMAT)?;
                let buffer = v.used.buffer.as_ref().expect("a buffer");
                let pixels = self.pixel_access(
                    buffer,
                    &v.used.buffer_infos,
                    0,
                    image_extent,
                    COLOR_FORMAT,
                    u32::from(p.uses_mip_maps),
                );
                let mut pixel_num = 0u32;
                for y in 0..RESOLUTION.height {
                    for x in 0..RESOLUTION.width {
                        let component = self.component(pixel_num % valid);
                        pixels.set_vec4(x, y, [component, component, component, 1.0]);
                        pixel_num += 1;
                    }
                }
                flush_alloc(self.device, buffer.get_allocation())?;
                for _ in 0..valid {
                    v.used.samplers.push(self.create_sampler(false)?);
                }
            }
            vk::DescriptorType::SAMPLED_IMAGE | vk::DescriptorType::COMBINED_IMAGE_SAMPLER => {
                v.used.samplers.push(self.create_sampler(false)?);
                let image_extent = self.image_extent();
                self.create_images(
                    &mut v.used.images,
                    &mut v.used.buffer_infos,
                    &mut v.used.buffer,
                    vk::BufferUsageFlags::TRANSFER_SRC,
                    image_extent,
                    COLOR_FORMAT,
                    valid,
                    p.uses_mip_maps,
                )?;
                self.create_images_views(&mut v.used.image_views, &v.used.images, COLOR_FORMAT)?;
                let buffer = v.used.buffer.as_ref().expect("a buffer");
                for image_idx in 0..valid as usize {
                    let component = self.component(image_idx as u32);
                    let color = [component, component, component, 1.0f32];
                    if p.uses_mip_maps {
                        let mip_count = compute_mip_map_count(image_extent);
                        for mip_idx in 0..mip_count {
                            self.pixel_access(
                                buffer,
                                &v.used.buffer_infos,
                                image_idx,
                                image_extent,
                                COLOR_FORMAT,
                                mip_idx,
                            )
                            .clear_vec4(CLEAR_COLOR);
                        }
                        self.pixel_access(
                            buffer,
                            &v.used.buffer_infos,
                            image_idx,
                            image_extent,
                            COLOR_FORMAT,
                            mip_count - 1,
                        )
                        .set_vec4(0, 0, color);
                    } else {
                        self.pixel_access(buffer, &v.used.buffer_infos, image_idx, image_extent, COLOR_FORMAT, 0)
                            .set_vec4(0, 0, color);
                    }
                }
                flush_alloc(self.device, buffer.get_allocation())?;
            }
            vk::DescriptorType::STORAGE_IMAGE => {
                let image_format = vk::Format::R32_UINT;
                let buffer_usage = vk::BufferUsageFlags::STORAGE_BUFFER
                    | vk::BufferUsageFlags::TRANSFER_SRC
                    | vk::BufferUsageFlags::TRANSFER_DST;
                self.create_images(
                    &mut v.used.images,
                    &mut v.used.buffer_infos,
                    &mut v.used.buffer,
                    buffer_usage,
                    SMALL_IMAGE_EXTENT,
                    image_format,
                    valid,
                    false,
                )?;
                let buffer = v.used.buffer.as_ref().expect("a buffer");
                for image_idx in 0..valid as usize {
                    self.pixel_access(
                        buffer,
                        &v.used.buffer_infos,
                        image_idx,
                        SMALL_IMAGE_EXTENT,
                        image_format,
                        0,
                    )
                    .clear_u32(10);
                }
                flush_alloc(self.device, buffer.get_allocation())?;

                // the additional image is the index container
                self.create_images(
                    &mut v.used.images,
                    &mut v.used.buffer_infos,
                    &mut v.index_buffer,
                    buffer_usage,
                    RESOLUTION,
                    image_format,
                    1,
                    false,
                )?;
                let primes = generate_primes(v.available_descriptor_count);
                let index_buffer = v.index_buffer.as_ref().expect("an index buffer");
                let pixels = self.pixel_access(
                    index_buffer,
                    &v.used.buffer_infos,
                    valid as usize,
                    RESOLUTION,
                    image_format,
                    0,
                );
                let mut pixel = 0u32;
                for y in 0..RESOLUTION.height {
                    for x in 0..RESOLUTION.width {
                        pixels.set_u32(x, y, primes[(pixel % valid) as usize]);
                        pixel += 1;
                    }
                }
                flush_alloc(self.device, index_buffer.get_allocation())?;
                self.create_images_views(&mut v.used.image_views, &v.used.images, image_format)?;
            }
            _ => return Err(TestError::InternalError("Unknown Descriptor Type".to_string())),
        }
        Ok(())
    }

    /// `createAndPopulateUnusedDescriptors` of every instance class
    fn populate_unused_descriptors(&self, v: &mut Vars<'a>) -> Result<(), TestError> {
        let p = &self.p;
        let limits = &self.context.get_device_properties().limits;
        match p.descriptor_type {
            vk::DescriptorType::STORAGE_BUFFER | vk::DescriptorType::STORAGE_BUFFER_DYNAMIC => {
                let alignment = limits.min_storage_buffer_offset_alignment as u32;
                self.create_buffers(
                    &mut v.unused.buffer_infos,
                    &mut v.unused.buffer,
                    1,
                    STORAGE_BUFFER_DATA_SIZE,
                    alignment,
                    vk::BufferUsageFlags::STORAGE_BUFFER,
                )?;
            }
            vk::DescriptorType::UNIFORM_BUFFER | vk::DescriptorType::UNIFORM_BUFFER_DYNAMIC => {
                let alignment = limits.min_uniform_buffer_offset_alignment as u32;
                self.create_buffers(
                    &mut v.unused.buffer_infos,
                    &mut v.unused.buffer,
                    1,
                    UNIFORM_BUFFER_DATA_SIZE,
                    alignment,
                    vk::BufferUsageFlags::UNIFORM_BUFFER,
                )?;
            }
            vk::DescriptorType::STORAGE_TEXEL_BUFFER | vk::DescriptorType::UNIFORM_TEXEL_BUFFER => {
                let usage = if p.descriptor_type == vk::DescriptorType::STORAGE_TEXEL_BUFFER {
                    vk::BufferUsageFlags::STORAGE_TEXEL_BUFFER
                } else {
                    vk::BufferUsageFlags::UNIFORM_TEXEL_BUFFER
                };
                let image_size = compute_image_size(SMALL_IMAGE_EXTENT, COLOR_FORMAT, false, ALL_LEVELS);
                self.create_buffers(
                    &mut v.unused.buffer_infos,
                    &mut v.unused.buffer,
                    1,
                    image_size,
                    16,
                    usage,
                )?;
                self.create_buffers_views(&mut v.unused.buffer_views, &v.unused.buffer_infos, COLOR_FORMAT)?;
            }
            vk::DescriptorType::INPUT_ATTACHMENT => {
                self.create_images(
                    &mut v.unused.images,
                    &mut v.unused.buffer_infos,
                    &mut v.unused.buffer,
                    vk::BufferUsageFlags::TRANSFER_SRC,
                    RESOLUTION,
                    COLOR_FORMAT,
                    1,
                    false,
                )?;
                self.create_images_views(&mut v.unused.image_views, &v.unused.images, COLOR_FORMAT)?;
            }
            vk::DescriptorType::SAMPLER => {
                let mut image_extent = RESOLUTION;
                if p.uses_mip_maps {
                    image_extent.width *= 2;
                    image_extent.height *= 2;
                }
                self.create_images(
                    &mut v.unused.images,
                    &mut v.unused.buffer_infos,
                    &mut v.unused.buffer,
                    vk::BufferUsageFlags::TRANSFER_SRC,
                    image_extent,
                    COLOR_FORMAT,
                    1,
                    p.uses_mip_maps,
                )?;
                self.create_images_views(&mut v.unused.image_views, &v.unused.images, COLOR_FORMAT)?;
                v.unused.samplers.push(self.create_sampler(p.uses_mip_maps)?);
            }
            vk::DescriptorType::SAMPLED_IMAGE => {
                v.unused.samplers.push(self.create_sampler(false)?);
                let image_extent = self.image_extent();
                self.create_images(
                    &mut v.unused.images,
                    &mut v.unused.buffer_infos,
                    &mut v.unused.buffer,
                    vk::BufferUsageFlags::TRANSFER_SRC,
                    image_extent,
                    COLOR_FORMAT,
                    1,
                    p.uses_mip_maps,
                )?;
                self.create_images_views(&mut v.unused.image_views, &v.unused.images, COLOR_FORMAT)?;
            }
            vk::DescriptorType::COMBINED_IMAGE_SAMPLER => {
                v.unused.samplers.push(self.create_sampler(false)?);
                let image_extent = self.image_extent();
                self.create_images(
                    &mut v.unused.images,
                    &mut v.unused.buffer_infos,
                    &mut v.unused.buffer,
                    vk::BufferUsageFlags::TRANSFER_SRC,
                    image_extent,
                    COLOR_FORMAT,
                    1,
                    p.uses_mip_maps,
                )?;
                self.create_images_views(&mut v.unused.image_views, &v.unused.images, COLOR_FORMAT)?;
            }
            vk::DescriptorType::STORAGE_IMAGE => {
                let image_format = vk::Format::R32_UINT;
                let buffer_usage = vk::BufferUsageFlags::STORAGE_BUFFER
                    | vk::BufferUsageFlags::TRANSFER_SRC
                    | vk::BufferUsageFlags::TRANSFER_DST;
                self.create_images(
                    &mut v.unused.images,
                    &mut v.unused.buffer_infos,
                    &mut v.unused.buffer,
                    buffer_usage,
                    SMALL_IMAGE_EXTENT,
                    image_format,
                    1,
                    false,
                )?;
                self.create_images_views(&mut v.unused.image_views, &v.unused.images, image_format)?;
            }
            _ => return Err(TestError::InternalError("Unknown Descriptor Type".to_string())),
        }
        Ok(())
    }

    /// `CommonDescriptorInstance::updateDescriptors` over the prime indices
    fn update_descriptors_at_primes(&self, v: &Vars<'a>, set: vk::DescriptorSet) {
        let primes = generate_primes(v.available_descriptor_count);
        for (prime_idx, &prime) in primes.iter().enumerate() {
            let mut image_info = vk::DescriptorImageInfo {
                sampler: vk::Sampler::null(),
                image_view: vk::ImageView::null(),
                image_layout: vk::ImageLayout::GENERAL,
            };
            let mut use_image = false;
            let mut buffer_info = None;
            let mut texel_view = None;
            match self.p.descriptor_type {
                vk::DescriptorType::STORAGE_BUFFER
                | vk::DescriptorType::STORAGE_BUFFER_DYNAMIC
                | vk::DescriptorType::UNIFORM_BUFFER
                | vk::DescriptorType::UNIFORM_BUFFER_DYNAMIC => {
                    buffer_info = Some(&v.used.buffer_infos[prime_idx]);
                }
                vk::DescriptorType::STORAGE_TEXEL_BUFFER | vk::DescriptorType::UNIFORM_TEXEL_BUFFER => {
                    buffer_info = Some(&v.used.buffer_infos[prime_idx]);
                    texel_view = Some(&*v.used.buffer_views[prime_idx]);
                }
                vk::DescriptorType::SAMPLER => {
                    image_info.sampler = *v.used.samplers[prime_idx];
                    use_image = true;
                }
                vk::DescriptorType::SAMPLED_IMAGE
                | vk::DescriptorType::STORAGE_IMAGE
                | vk::DescriptorType::INPUT_ATTACHMENT => {
                    image_info.image_view = *v.used.image_views[prime_idx];
                    use_image = true;
                }
                _ => {}
            }
            self.write_descriptor(
                set,
                BINDING_TEST_OBJECT,
                prime,
                self.p.descriptor_type,
                use_image.then_some(&image_info),
                buffer_info,
                texel_view,
            );
        }
    }

    /// `updateDescriptors` of the instance classes (the base class, or the override of the type)
    fn update_descriptors(&self, v: &Vars<'a>, set: vk::DescriptorSet) {
        match self.p.descriptor_type {
            vk::DescriptorType::STORAGE_BUFFER_DYNAMIC | vk::DescriptorType::UNIFORM_BUFFER_DYNAMIC => {
                // DynamicBuffersInstance::updateDescriptors: every element refers to the whole buffer, the offset comes at bind time
                let buffer_info = vk::DescriptorBufferInfo {
                    buffer: v.used.buffer.as_ref().expect("a buffer").get(),
                    offset: 0,
                    range: v.data_alignment,
                };
                for element in 0..v.available_descriptor_count {
                    self.write_descriptor(
                        set,
                        BINDING_TEST_OBJECT,
                        element,
                        self.p.descriptor_type,
                        None,
                        Some(&buffer_info),
                        None,
                    );
                }
            }
            vk::DescriptorType::SAMPLER => {
                let image_info = vk::DescriptorImageInfo {
                    sampler: vk::Sampler::null(),
                    image_view: *v.used.image_views[0],
                    image_layout: vk::ImageLayout::GENERAL,
                };
                self.write_descriptor(
                    set,
                    BINDING_ADDITIONAL,
                    0,
                    vk::DescriptorType::SAMPLED_IMAGE,
                    Some(&image_info),
                    None,
                    None,
                );
                self.update_descriptors_at_primes(v, set);
            }
            vk::DescriptorType::SAMPLED_IMAGE => {
                let image_info = vk::DescriptorImageInfo {
                    sampler: *v.used.samplers[0],
                    image_view: vk::ImageView::null(),
                    image_layout: vk::ImageLayout::UNDEFINED,
                };
                self.write_descriptor(
                    set,
                    BINDING_ADDITIONAL,
                    0,
                    vk::DescriptorType::SAMPLER,
                    Some(&image_info),
                    None,
                    None,
                );
                self.update_descriptors_at_primes(v, set);
            }
            vk::DescriptorType::COMBINED_IMAGE_SAMPLER => {
                let primes = generate_primes(v.available_descriptor_count);
                for (prime_idx, &prime) in primes.iter().enumerate() {
                    let image_info = vk::DescriptorImageInfo {
                        sampler: *v.used.samplers[0],
                        image_view: *v.used.image_views[prime_idx],
                        image_layout: vk::ImageLayout::GENERAL,
                    };
                    self.write_descriptor(
                        set,
                        BINDING_TEST_OBJECT,
                        prime,
                        vk::DescriptorType::COMBINED_IMAGE_SAMPLER,
                        Some(&image_info),
                        None,
                        None,
                    );
                }
            }
            vk::DescriptorType::STORAGE_IMAGE => {
                // the image at the last index is the index container
                let image_info = vk::DescriptorImageInfo {
                    sampler: vk::Sampler::null(),
                    image_view: *v.used.image_views[v.valid_descriptor_count as usize],
                    image_layout: vk::ImageLayout::GENERAL,
                };
                self.write_descriptor(
                    set,
                    BINDING_ADDITIONAL,
                    0,
                    vk::DescriptorType::STORAGE_IMAGE,
                    Some(&image_info),
                    None,
                    None,
                );
                self.update_descriptors_at_primes(v, set);
            }
            _ => self.update_descriptors_at_primes(v, set),
        }
    }

    /// `updateUnusedDescriptors`
    fn update_unused_descriptors(&self, v: &Vars<'a>, set: vk::DescriptorSet) {
        let primes = generate_primes(v.available_descriptor_count);
        let mut prime_index = 0usize;
        for i in 0..v.available_descriptor_count {
            if prime_index < primes.len() && i == primes[prime_index] {
                prime_index += 1;
                continue;
            }
            let mut image_info = vk::DescriptorImageInfo {
                sampler: vk::Sampler::null(),
                image_view: vk::ImageView::null(),
                image_layout: vk::ImageLayout::GENERAL,
            };
            let mut use_image = false;
            let mut buffer_info = None;
            let mut texel_view = None;
            match self.p.descriptor_type {
                vk::DescriptorType::STORAGE_BUFFER
                | vk::DescriptorType::STORAGE_BUFFER_DYNAMIC
                | vk::DescriptorType::UNIFORM_BUFFER
                | vk::DescriptorType::UNIFORM_BUFFER_DYNAMIC => {
                    buffer_info = Some(&v.unused.buffer_infos[0]);
                }
                vk::DescriptorType::STORAGE_TEXEL_BUFFER | vk::DescriptorType::UNIFORM_TEXEL_BUFFER => {
                    buffer_info = Some(&v.unused.buffer_infos[0]);
                    texel_view = Some(&*v.unused.buffer_views[0]);
                }
                vk::DescriptorType::SAMPLER => {
                    image_info.sampler = *v.unused.samplers[0];
                    use_image = true;
                }
                vk::DescriptorType::SAMPLED_IMAGE
                | vk::DescriptorType::STORAGE_IMAGE
                | vk::DescriptorType::INPUT_ATTACHMENT => {
                    image_info.image_view = *v.unused.image_views[0];
                    use_image = true;
                }
                vk::DescriptorType::COMBINED_IMAGE_SAMPLER => {
                    image_info.sampler = *v.unused.samplers[0];
                    image_info.image_view = *v.unused.image_views[0];
                    use_image = true;
                }
                _ => {}
            }
            self.write_descriptor(
                set,
                BINDING_TEST_OBJECT,
                i,
                self.p.descriptor_type,
                use_image.then_some(&image_info),
                buffer_info,
                texel_view,
            );
        }
    }

    // ---------------------------------------------------------------------------------------------------------------
    // commands
    // ---------------------------------------------------------------------------------------------------------------

    /// `ut::recordCopyBufferToImage`
    #[allow(clippy::too_many_arguments)]
    fn record_copy_buffer_to_image(
        &self,
        cmd: vk::CommandBuffer,
        src_stage: vk::PipelineStageFlags,
        dst_stage: vk::PipelineStageFlags,
        buffer_info: &vk::DescriptorBufferInfo,
        image: &ImageAlloc<'_>,
        old_layout: vk::ImageLayout,
        new_layout: vk::ImageLayout,
    ) {
        let mut regions = Vec::new();
        let mut width = image.extent.width;
        let mut height = image.extent.height;
        let mut buffer_offset = buffer_info.offset;
        for mip_idx in 0..image.levels {
            let image_size = compute_image_size(image.extent, image.format, true, mip_idx);
            regions.push(vk::BufferImageCopy {
                buffer_offset,
                buffer_row_length: width,
                buffer_image_height: height,
                image_subresource: make_image_subresource_layers(vk::ImageAspectFlags::COLOR, mip_idx, 0, 1),
                image_offset: vk::Offset3D { x: 0, y: 0, z: 0 },
                image_extent: vk::Extent3D {
                    width,
                    height,
                    depth: 1,
                },
            });
            buffer_offset += u64::from(image_size);
            width /= 2;
            height /= 2;
        }
        let range = make_image_subresource_range(vk::ImageAspectFlags::COLOR, 0, image.levels, 0, 1);
        let barrier_before = make_image_memory_barrier(
            vk::AccessFlags::empty(),
            vk::AccessFlags::TRANSFER_WRITE,
            old_layout,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            image.image.get(),
            range,
        );
        let buffer_barrier = make_buffer_memory_barrier(
            pipeline_access_from_stage(src_stage, false),
            vk::AccessFlags::TRANSFER_READ,
            buffer_info.buffer,
            buffer_info.offset,
            buffer_info.range,
        );
        let barrier_after = make_image_memory_barrier(
            vk::AccessFlags::TRANSFER_WRITE,
            pipeline_access_from_stage(dst_stage, true) | pipeline_access_from_stage(dst_stage, false),
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            new_layout,
            image.image.get(),
            range,
        );
        unsafe {
            self.device.cmd_pipeline_barrier(
                cmd,
                src_stage,
                vk::PipelineStageFlags::TRANSFER,
                vk::DependencyFlags::empty(),
                &[] as &[vk::MemoryBarrier],
                &[buffer_barrier],
                &[barrier_before],
            );
            self.device.cmd_copy_buffer_to_image(
                cmd,
                buffer_info.buffer,
                image.image.get(),
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &regions,
            );
            self.device.cmd_pipeline_barrier(
                cmd,
                vk::PipelineStageFlags::TRANSFER,
                dst_stage,
                vk::DependencyFlags::empty(),
                &[] as &[vk::MemoryBarrier],
                &[] as &[vk::BufferMemoryBarrier],
                &[barrier_after],
            );
        }
    }

    /// `ut::recordCopyImageToBuffer`; upstream passes a zero image barrier count for its closing barrier, so there is none
    fn record_copy_image_to_buffer(
        &self,
        cmd: vk::CommandBuffer,
        src_stage: vk::PipelineStageFlags,
        image: &ImageAlloc<'_>,
        old_layout: vk::ImageLayout,
        buffer_info: &vk::DescriptorBufferInfo,
    ) {
        let region = vk::BufferImageCopy {
            buffer_offset: buffer_info.offset,
            buffer_row_length: image.extent.width,
            buffer_image_height: image.extent.height,
            image_subresource: make_image_subresource_layers(vk::ImageAspectFlags::COLOR, 0, 0, 1),
            image_offset: vk::Offset3D { x: 0, y: 0, z: 0 },
            image_extent: image.extent,
        };
        let barrier_before = make_image_memory_barrier(
            pipeline_access_from_stage(src_stage, false),
            vk::AccessFlags::TRANSFER_READ,
            old_layout,
            vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
            image.image.get(),
            make_image_subresource_range(vk::ImageAspectFlags::COLOR, 0, 1, 0, 1),
        );
        unsafe {
            self.device.cmd_pipeline_barrier(
                cmd,
                src_stage,
                vk::PipelineStageFlags::TRANSFER,
                vk::DependencyFlags::empty(),
                &[] as &[vk::MemoryBarrier],
                &[] as &[vk::BufferMemoryBarrier],
                &[barrier_before],
            );
            self.device.cmd_copy_image_to_buffer(
                cmd,
                image.image.get(),
                vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                buffer_info.buffer,
                &[region],
            );
        }
    }

    /// `copyBuffersToImages`
    fn copy_buffers_to_images(&self, v: &Vars<'a>, cmd: vk::CommandBuffer) {
        let dst_stage = if self.p.compute {
            vk::PipelineStageFlags::COMPUTE_SHADER
        } else {
            vk::PipelineStageFlags::FRAGMENT_SHADER
        };
        for (info, image) in v.used.buffer_infos.iter().zip(&v.used.images) {
            self.record_copy_buffer_to_image(
                cmd,
                vk::PipelineStageFlags::TOP_OF_PIPE,
                dst_stage,
                info,
                image,
                vk::ImageLayout::UNDEFINED,
                vk::ImageLayout::GENERAL,
            );
        }
    }

    /// `copyImagesToBuffers`
    fn copy_images_to_buffers(&self, v: &Vars<'a>, cmd: vk::CommandBuffer) {
        let src_stage = if self.p.compute {
            vk::PipelineStageFlags::COMPUTE_SHADER
        } else {
            vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT
        };
        for (info, image) in v.used.buffer_infos.iter().zip(&v.used.images) {
            self.record_copy_image_to_buffer(cmd, src_stage, image, vk::ImageLayout::GENERAL, info);
        }
    }

    /// The first pass of `iterateCommandBegin`: the colour attachment is cleared and moved to COLOR_ATTACHMENT_OPTIMAL
    fn clear_color_attachment(&self, v: &Vars<'a>, cmd: vk::CommandBuffer) {
        let image = v.frame.as_ref().expect("a frame buffer").image.image.get();
        let range = vk::ImageSubresourceRange {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            base_mip_level: 0,
            level_count: vk::REMAINING_MIP_LEVELS,
            base_array_layer: 0,
            layer_count: vk::REMAINING_ARRAY_LAYERS,
        };
        let pre = make_image_memory_barrier(
            vk::AccessFlags::empty(),
            vk::AccessFlags::TRANSFER_WRITE,
            vk::ImageLayout::UNDEFINED,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            image,
            range,
        );
        let post = make_image_memory_barrier(
            vk::AccessFlags::TRANSFER_WRITE,
            vk::AccessFlags::COLOR_ATTACHMENT_READ | vk::AccessFlags::COLOR_ATTACHMENT_WRITE,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
            image,
            range,
        );
        let clear_color = vk::ClearColorValue { float32: CLEAR_COLOR };
        unsafe {
            self.device.cmd_pipeline_barrier(
                cmd,
                vk::PipelineStageFlags::BOTTOM_OF_PIPE,
                vk::PipelineStageFlags::TRANSFER,
                vk::DependencyFlags::empty(),
                &[] as &[vk::MemoryBarrier],
                &[] as &[vk::BufferMemoryBarrier],
                &[pre],
            );
            self.device.cmd_clear_color_image(
                cmd,
                image,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &clear_color,
                &[range],
            );
            self.device.cmd_pipeline_barrier(
                cmd,
                vk::PipelineStageFlags::TRANSFER,
                vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
                vk::DependencyFlags::empty(),
                &[] as &[vk::MemoryBarrier],
                &[] as &[vk::BufferMemoryBarrier],
                &[post],
            );
        }
    }

    /// `iterateCommandBegin`
    fn command_begin(
        &self,
        v: &mut Vars<'a>,
        bound: &Bound,
        cmd: vk::CommandBuffer,
        first_pass: bool,
    ) -> Result<(), TestError> {
        let p = &self.p;
        if p.lifetime_check {
            self.populate_unused_descriptors(v)?;
            if !p.update_after_bind {
                self.update_unused_descriptors(v, bound.set);
            }
        }

        begin_command_buffer(self.device, cmd)?;

        if !p.compute && first_pass {
            self.clear_color_attachment(v, cmd);
        }

        if p.calculate_in_loop {
            let mut rnd = Random::new(p.descriptor_type.as_raw() as u32);
            let quarter = v.vertex_count / 4;
            v.lower_bound = rnd.get_uint32() % quarter;
            v.upper_bound = (rnd.get_uint32() % quarter) + (3 * quarter);
            let mut push_constants = Vec::with_capacity(8);
            push_constants.extend_from_slice(&(v.lower_bound as i32).to_ne_bytes());
            push_constants.extend_from_slice(&(v.upper_bound as i32).to_ne_bytes());
            unsafe {
                self.device
                    .cmd_push_constants(cmd, bound.layout, self.stage_flags(), 0, &push_constants)
            };
        }

        if !p.compute {
            let buffer = v.vertex_attributes.as_ref().expect("a vertex buffer").get();
            unsafe { self.device.cmd_bind_vertex_buffers(cmd, 0, &[buffer], &[0]) };
        }

        if let Some(enumerator_set) = bound.enumerator_set {
            unsafe {
                self.device.cmd_bind_descriptor_sets(
                    cmd,
                    self.bind_point(),
                    bound.layout,
                    1,
                    &[enumerator_set],
                    &[] as &[u32],
                )
            };
        }

        if !is_dynamic_descriptor(p.descriptor_type) {
            unsafe {
                self.device.cmd_bind_descriptor_sets(
                    cmd,
                    self.bind_point(),
                    bound.layout,
                    0,
                    &[bound.set],
                    &[] as &[u32],
                )
            };
        }

        unsafe { self.device.cmd_bind_pipeline(cmd, self.bind_point(), bound.pipeline) };
        Ok(())
    }

    /// `commandReadFrameBuffer`: records the copy of the frame buffer image to a host buffer
    fn record_read_frame_buffer(
        &self,
        v: &Vars<'a>,
        cmd: vk::CommandBuffer,
    ) -> Result<BufferWithMemory<'a>, TestError> {
        let frame = v.frame.as_ref().expect("a frame buffer");
        let buffer_size = u64::from(compute_image_size(
            frame.image.extent,
            frame.image.format,
            false,
            ALL_LEVELS,
        ));
        let buffer = BufferWithMemory::new(
            self.device,
            self.context.get_default_allocator(),
            make_buffer_create_info(buffer_size, vk::BufferUsageFlags::TRANSFER_DST),
            MemoryRequirement::HOST_VISIBLE,
        )?;
        let image = frame.image.image.get();
        let range = make_image_subresource_range(vk::ImageAspectFlags::COLOR, 0, 1, 0, 1);
        let barrier_before = make_image_memory_barrier(
            vk::AccessFlags::COLOR_ATTACHMENT_WRITE,
            vk::AccessFlags::TRANSFER_READ,
            vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
            vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
            image,
            range,
        );
        let copy_region = vk::BufferImageCopy {
            buffer_offset: 0,
            buffer_row_length: frame.image.extent.width,
            buffer_image_height: frame.image.extent.height,
            image_subresource: make_image_subresource_layers(vk::ImageAspectFlags::COLOR, 0, 0, 1),
            image_offset: vk::Offset3D { x: 0, y: 0, z: 0 },
            image_extent: frame.image.extent,
        };
        let buffer_barrier = make_buffer_memory_barrier(
            vk::AccessFlags::TRANSFER_WRITE,
            vk::AccessFlags::HOST_READ,
            buffer.get(),
            0,
            buffer_size,
        );
        let barrier_after = make_image_memory_barrier(
            vk::AccessFlags::TRANSFER_READ,
            vk::AccessFlags::COLOR_ATTACHMENT_WRITE,
            vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
            vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
            image,
            range,
        );
        unsafe {
            self.device.cmd_pipeline_barrier(
                cmd,
                vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
                vk::PipelineStageFlags::TRANSFER,
                vk::DependencyFlags::empty(),
                &[] as &[vk::MemoryBarrier],
                &[] as &[vk::BufferMemoryBarrier],
                &[barrier_before],
            );
            self.device.cmd_copy_image_to_buffer(
                cmd,
                image,
                vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                buffer.get(),
                &[copy_region],
            );
            self.device.cmd_pipeline_barrier(
                cmd,
                vk::PipelineStageFlags::TRANSFER,
                vk::PipelineStageFlags::HOST | vk::PipelineStageFlags::ALL_GRAPHICS,
                vk::DependencyFlags::empty(),
                &[] as &[vk::MemoryBarrier],
                &[buffer_barrier],
                &[barrier_after],
            );
        }
        Ok(buffer)
    }

    // ---------------------------------------------------------------------------------------------------------------
    // verification
    // ---------------------------------------------------------------------------------------------------------------

    /// `tcu::floatThresholdCompare` of the colour attachment against `iterateCollectResults(.., false)`
    fn verify_frame(&self, v: &Vars<'a>, program_result: &BufferWithMemory<'_>) -> Result<bool, TestError> {
        invalidate_alloc(self.device, program_result.get_allocation())?;
        let pixel_count = (RESOLUTION.width * RESOLUTION.height) as usize;
        let bytes =
            unsafe { std::slice::from_raw_parts(program_result.get_allocation().get_host_ptr(), pixel_count * 16) };
        for pixel_num in 0..pixel_count {
            let component = self.component(pixel_num as u32 % v.valid_descriptor_count);
            let reference = [component, component, component, 1.0f32];
            for (channel, &expected) in reference.iter().enumerate() {
                let offset = pixel_num * 16 + channel * 4;
                let value = f32::from_ne_bytes(bytes[offset..offset + 4].try_into().expect("four bytes"));
                if (value - expected).abs() > 0.02 || value.is_nan() {
                    log::info!(
                        "Float Threshold Compare: pixel ({}, {}) channel {channel}: expected {expected}, got {value}",
                        pixel_num % RESOLUTION.width as usize,
                        pixel_num / RESOLUTION.width as usize
                    );
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    /// `verifyVertexWriteResults` of the storage buffer and storage texel buffer instances
    fn verify_vertex_write_results(&self, v: &Vars<'a>) -> Result<bool, TestError> {
        let buffer = v.used.buffer.as_ref().expect("a descriptors buffer");
        invalidate_alloc(self.device, buffer.get_allocation())?;
        let threshold = 0.002f32;
        let primes = generate_primes(v.available_descriptor_count);
        log::info!("Available descriptor count: {}", v.available_descriptor_count);
        log::info!("Valid descriptor count:     {}", v.valid_descriptor_count);

        for prime_idx in 0..v.valid_descriptor_count as usize {
            let prime = primes[prime_idx];
            let component = self.component(prime % v.valid_descriptor_count);
            let reference = [component, component, component, 1.0f32];
            let real = match self.p.descriptor_type {
                vk::DescriptorType::STORAGE_TEXEL_BUFFER => self
                    .pixel_access(
                        buffer,
                        &v.used.buffer_infos,
                        prime_idx,
                        SMALL_IMAGE_EXTENT,
                        COLOR_FORMAT,
                        0,
                    )
                    .get_vec4(1, 0),
                _ => {
                    let info = &v.used.buffer_infos[prime_idx];
                    let pixels = Pixels {
                        ptr: unsafe { v.used.host_ptr().add(info.offset as usize) },
                        width: 1,
                        height: 1,
                        texel_size: 16,
                    };
                    pixels.get_vec4(0, 0)
                }
            };
            if reference
                .iter()
                .zip(real.iter())
                .any(|(expected, got)| (expected - got).abs() > threshold || got.is_nan())
            {
                log::info!(
                    "Error in valid descriptor {prime_idx} (descriptor {prime}): expected {reference:?} but found {real:?} (threshold {threshold})"
                );
                return Ok(false);
            }
        }
        Ok(true)
    }

    // ---------------------------------------------------------------------------------------------------------------
    // the passes
    // ---------------------------------------------------------------------------------------------------------------

    /// `queuePass` of `CommonDescriptorInstance`, `DynamicBuffersInstance` and `StorageImageInstance`
    fn queue_pass(&self, queue: vk::Queue, queue_family_index: u32) -> TestOutcome {
        let device = self.device;
        let p = &self.p;
        let mut v = Vars::default();

        // iterateCommandSetup
        let command_pool = make_command_pool(device, queue_family_index)?;
        v.render_area = vk::Rect2D {
            offset: vk::Offset2D { x: 0, y: 0 },
            extent: vk::Extent2D {
                width: RESOLUTION.width,
                height: RESOLUTION.height,
            },
        };
        v.vertex_count = RESOLUTION.width * RESOLUTION.height;
        v.lower_bound = 0;
        v.upper_bound = v.vertex_count;

        let (descriptor_set_layout, available) = self.create_descriptor_set_layout()?;
        v.available_descriptor_count = available;
        v.valid_descriptor_count = generate_primes(available).len() as u32;
        let descriptor_pool = self.create_descriptor_pool(available)?;
        let descriptor_set = make_descriptor_set(device, *descriptor_pool, *descriptor_set_layout)?;

        let mut set_layouts = vec![*descriptor_set_layout];
        let enumerator = if p.calculate_in_loop {
            let enumerator = self.init_enumerator(v.vertex_count, available)?;
            set_layouts.push(*enumerator.layout);
            Some(enumerator)
        } else {
            None
        };
        let pipeline_layout = self.create_pipeline_layout(&set_layouts)?;

        self.populate_descriptors(&mut v)?;

        let render_pass = self.create_render_pass(&v)?;
        let render_pass_handle = render_pass.as_ref().map_or_else(vk::RenderPass::null, |pass| **pass);
        let pipeline = self.create_pipeline(*pipeline_layout, render_pass_handle)?;

        let cmd_buffer = allocate_command_buffer(device, *command_pool, vk::CommandBufferLevel::PRIMARY)?;
        let cmd = cmd_buffer.get();

        if !p.compute {
            v.vertex_attributes = Some(self.create_vertex_attribute_buffer(available)?);
            let extra_views: Vec<vk::ImageView> = if p.descriptor_type == vk::DescriptorType::INPUT_ATTACHMENT {
                v.used.image_views.iter().map(|view| view.get()).collect()
            } else {
                Vec::new()
            };
            v.frame = Some(self.create_frame_buffer(render_pass_handle, &extra_views)?);
        }

        if let Some(enumerator) = &enumerator {
            self.update_enumerator(enumerator);
        }
        if !p.update_after_bind {
            self.update_descriptors(&v, descriptor_set.get());
        }

        let bound = Bound {
            set: descriptor_set.get(),
            layout: *pipeline_layout,
            pipeline: *pipeline,
            enumerator_set: enumerator.as_ref().map(|enumerator| enumerator.set.get()),
        };

        if p.compute {
            return self.compute_pass(&mut v, &bound, queue, cmd);
        }

        // DynamicBuffersInstance::queuePass: the offsets of the valid descriptors, zero for the rest
        let mut dynamic_offsets = Vec::new();
        if is_dynamic_descriptor(p.descriptor_type) {
            let primes = generate_primes(available);
            let mut valid_idx = 0usize;
            for desc_idx in 0..available {
                if valid_idx < primes.len() && primes[valid_idx] == desc_idx {
                    dynamic_offsets.push((valid_idx as u64 * v.data_alignment) as u32);
                    valid_idx += 1;
                } else {
                    dynamic_offsets.push(0);
                }
            }
        }

        let tile_width = RESOLUTION.width / 4;
        let tile_height = RESOLUTION.height / 4;
        v.render_area.extent.width = tile_width;
        v.render_area.extent.height = tile_height;

        let mut first_pass = true;
        let mut program_result = None;
        for x in 0..4u32 {
            for y in 0..4u32 {
                v.render_area.offset.x = (x * RESOLUTION.width / 4) as i32;
                v.render_area.offset.y = (y * RESOLUTION.height / 4) as i32;

                self.command_begin(&mut v, &bound, cmd, first_pass)?;

                if is_dynamic_descriptor(p.descriptor_type) {
                    unsafe {
                        device.cmd_bind_descriptor_sets(
                            cmd,
                            vk::PipelineBindPoint::GRAPHICS,
                            bound.layout,
                            0,
                            &[bound.set],
                            &dynamic_offsets,
                        )
                    };
                }
                if first_pass && p.copy_buffers_to_images {
                    self.copy_buffers_to_images(&v, cmd);
                }
                first_pass = false;

                if p.update_after_bind {
                    self.update_descriptors(&v, bound.set);
                }

                let clear_values = [clear_value_color(CLEAR_COLOR)];
                let render_pass_begin = vk::RenderPassBeginInfo::builder()
                    .render_pass(render_pass_handle)
                    .framebuffer(v.frame.as_ref().expect("a frame buffer").buffer.get())
                    .render_area(v.render_area)
                    .clear_values(&clear_values);
                unsafe {
                    device.cmd_set_scissor(cmd, 0, &[v.render_area]);
                    device.cmd_begin_render_pass(cmd, &render_pass_begin, vk::SubpassContents::INLINE);
                    device.cmd_draw(cmd, v.vertex_count, 1, 0, 0);
                    device.cmd_end_render_pass(cmd);
                }

                // iterateCommandEnd: the unused resources go before the submission
                if p.lifetime_check {
                    v.unused.destroy_all_but_buffer();
                }
                program_result = Some(self.record_read_frame_buffer(&v, cmd)?);
                end_command_buffer(device, cmd)?;
                submit_commands_and_wait(device, queue, cmd)?;
            }
        }

        let program_result = program_result.expect("the passes ran");
        let mut result = self.verify_frame(&v, &program_result)?;
        if p.allow_vertex_storing {
            result = self.verify_vertex_write_results(&v)? && result;
        }
        if result {
            Ok(TestStatus::pass("Pass"))
        } else {
            Ok(TestStatus::fail("Failed -- check log for details"))
        }
    }

    /// `StorageImageInstance::queuePass` and its `iterateCollectResults`
    fn compute_pass(&self, v: &mut Vars<'a>, bound: &Bound, queue: vk::Queue, cmd: vk::CommandBuffer) -> TestOutcome {
        let device = self.device;
        let p = &self.p;

        self.command_begin(v, bound, cmd, true)?;
        if p.update_after_bind {
            self.update_descriptors(v, bound.set);
        }
        self.copy_buffers_to_images(v, cmd);

        let (group_count_x, group_count_y) = if p.calculate_in_loop {
            (1, 1)
        } else {
            (
                v.render_area.extent.width / if p.min_non_uniform { 1 } else { MIN_WORK_GROUP_SIZE },
                v.render_area.extent.height,
            )
        };
        unsafe { device.cmd_dispatch(cmd, group_count_x, group_count_y, 1) };
        self.copy_images_to_buffers(v, cmd);

        if p.lifetime_check {
            v.unused.destroy_all_but_buffer();
        }
        end_command_buffer(device, cmd)?;
        submit_commands_and_wait(device, queue, cmd)?;

        let valid = v.valid_descriptor_count;
        let buffer = v.used.buffer.as_ref().expect("a descriptors buffer");
        invalidate_alloc(device, buffer.get_allocation())?;

        let mut program = Vec::with_capacity(v.vertex_count as usize);
        for pixel_num in 0..v.vertex_count {
            let image_idx = (pixel_num % valid) as usize;
            let image = &v.used.images[image_idx];
            program.push(
                self.pixel_access(buffer, &v.used.buffer_infos, image_idx, image.extent, image.format, 0)
                    .get_u32(0, 0),
            );
        }

        let mut increments = vec![10u32; valid as usize];
        for inv_idx in v.lower_bound..v.upper_bound {
            increments[(inv_idx % valid) as usize] += 1;
        }
        let matches = program
            .iter()
            .enumerate()
            .all(|(inv_idx, &value)| value == increments[inv_idx % valid as usize]);
        if !matches {
            log::info!("Float Threshold Compare: the storage image counters differ from the reference");
        }
        if matches {
            Ok(TestStatus::pass("Pass"))
        } else {
            Ok(TestStatus::fail("Failed -- check log for details"))
        }
    }
}

/// `MultiQueueRunnerTestInstance` queues: the universal queue, plus the compute only one for `COMPUTE_QUEUE`
fn queues_of(context: &Context<'_>, compute: bool) -> Vec<(vk::Queue, u32)> {
    let mut queues = vec![(
        context.get_universal_queue(),
        context.get_universal_queue_family_index(),
    )];
    if compute
        && let Some((queue, family)) = context.get_compute_queue()
        && family != context.get_universal_queue_family_index()
    {
        queues.push((queue, family));
    }
    queues
}

/// `MultiQueueRunnerTestInstance::iterate`
fn run_on_queues(
    queues: Vec<(vk::Queue, u32)>,
    mut queue_pass: impl FnMut(vk::Queue, u32) -> TestOutcome,
) -> TestOutcome {
    if queues.len() == 1 {
        return queue_pass(queues[0].0, queues[0].1);
    }

    let mut failures = String::new();
    let mut not_supported: Option<String> = None;
    for (queue, family_index) in queues {
        match queue_pass(queue, family_index) {
            Ok(status) if status.is_fail() => failures.push_str(&format!(
                "Test failed on queue family {family_index} with description: {}\n",
                status.description()
            )),
            Ok(_) => {}
            Err(TestError::NotSupported(message)) => {
                not_supported.get_or_insert(format!(
                    "Test exception (NotSupported) thrown on queue family {family_index} with description: {message}"
                ));
            }
            Err(TestError::Fail(message)) => failures.push_str(&format!(
                "Test exception (Fail) thrown on queue family {family_index} with description: {message}"
            )),
            Err(error) => return Err(error),
        }
    }

    if !failures.is_empty() {
        return Ok(TestStatus::fail(failures));
    }
    if let Some(message) = not_supported {
        return Err(TestError::NotSupported(message));
    }
    Ok(TestStatus::pass(""))
}

/// `DescriptorIndexingTestCase::checkSupport`
fn check_case_support(context: &Context<'_>, case: &DescriptorSetsCase) -> Result<(), TestError> {
    context.require_device_functionality("VK_EXT_descriptor_indexing")?;

    let mut feats = vk::PhysicalDeviceDescriptorIndexingFeatures::default();
    {
        let mut features2 = vk::PhysicalDeviceFeatures2::builder().push_next(&mut feats);
        unsafe {
            context
                .get_instance()
                .get_physical_device_features2(context.get_physical_device(), &mut features2)
        };
    }
    let supported = |flag: vk::Bool32| flag != vk::FALSE;

    if case.uses_runtime_array && !supported(feats.runtime_descriptor_array) {
        return Err(TestError::NotSupported(
            "runtimeDescriptorArray not supported".to_string(),
        ));
    }

    let (non_uniform, after_bind, what, after_bind_what): (vk::Bool32, Option<vk::Bool32>, &str, &str) =
        match descriptor_type_of(case) {
            vk::DescriptorType::STORAGE_BUFFER => (
                feats.shader_storage_buffer_array_non_uniform_indexing,
                Some(feats.descriptor_binding_storage_buffer_update_after_bind),
                "storage buffer descriptor arrays",
                "storage buffer descriptors",
            ),
            vk::DescriptorType::UNIFORM_BUFFER => (
                feats.shader_uniform_buffer_array_non_uniform_indexing,
                Some(feats.descriptor_binding_uniform_buffer_update_after_bind),
                "uniform buffer descriptor arrays",
                "uniform buffer descriptors",
            ),
            vk::DescriptorType::STORAGE_TEXEL_BUFFER => (
                feats.shader_storage_texel_buffer_array_non_uniform_indexing,
                Some(feats.descriptor_binding_storage_texel_buffer_update_after_bind),
                "storage texel buffer descriptor arrays",
                "storage texel buffer descriptors",
            ),
            vk::DescriptorType::UNIFORM_TEXEL_BUFFER => (
                feats.shader_uniform_texel_buffer_array_non_uniform_indexing,
                Some(feats.descriptor_binding_uniform_texel_buffer_update_after_bind),
                "uniform texel buffer descriptor arrays",
                "uniform texel buffer descriptors",
            ),
            vk::DescriptorType::STORAGE_BUFFER_DYNAMIC => (
                feats.shader_storage_buffer_array_non_uniform_indexing,
                None,
                "storage buffer dynamic descriptor arrays",
                "storage buffer dynamic descriptors",
            ),
            vk::DescriptorType::UNIFORM_BUFFER_DYNAMIC => (
                feats.shader_uniform_buffer_array_non_uniform_indexing,
                None,
                "uniform buffer dynamic descriptor arrays",
                "uniform buffer dynamic descriptors",
            ),
            vk::DescriptorType::INPUT_ATTACHMENT => (
                feats.shader_input_attachment_array_non_uniform_indexing,
                None,
                "input attachment descriptor arrays",
                "input attachment descriptors",
            ),
            vk::DescriptorType::SAMPLER => (
                feats.shader_sampled_image_array_non_uniform_indexing,
                Some(feats.descriptor_binding_sampled_image_update_after_bind),
                "sampler descriptor arrays",
                "sampler descriptors",
            ),
            vk::DescriptorType::SAMPLED_IMAGE => (
                feats.shader_sampled_image_array_non_uniform_indexing,
                Some(feats.descriptor_binding_sampled_image_update_after_bind),
                "sampled image descriptor arrays",
                "sampled image descriptors",
            ),
            vk::DescriptorType::COMBINED_IMAGE_SAMPLER => (
                feats.shader_sampled_image_array_non_uniform_indexing,
                Some(feats.descriptor_binding_sampled_image_update_after_bind),
                "combined image sampler descriptor arrays",
                "combined image sampler descriptors",
            ),
            vk::DescriptorType::STORAGE_IMAGE => (
                feats.shader_storage_image_array_non_uniform_indexing,
                Some(feats.descriptor_binding_storage_image_update_after_bind),
                "storage image descriptor arrays",
                "storage image descriptors",
            ),
            _ => return Err(TestError::InternalError("Unknown Descriptor Type".to_string())),
        };
    if !supported(non_uniform) {
        return Err(TestError::NotSupported(format!(
            "Non-uniform indexing over {what} is not supported."
        )));
    }
    if case.update_after_bind {
        match after_bind {
            Some(flag) if supported(flag) => {}
            _ => {
                return Err(TestError::NotSupported(format!(
                    "Update after bind for {after_bind_what} is not supported."
                )));
            }
        }
    }
    Ok(())
}

/// `DescriptorIndexingTestCase`
struct DescriptorSetsTestCase {
    case: &'static DescriptorSetsCase,
}

impl TestCase for DescriptorSetsTestCase {
    fn name(&self) -> &str {
        self.case.name
    }

    fn check_support(&self, context: &Context<'_>) -> Result<(), TestError> {
        check_case_support(context, self.case)
    }

    fn programs(&self) -> BinaryCollection {
        self.case.programs
    }

    fn create_instance<'a>(&'a self, context: &'a Context<'a>) -> Box<dyn TestInstance + 'a> {
        Box::new(DescriptorSetsTestInstance {
            context,
            env: Env::new(context, self.case),
        })
    }
}

struct DescriptorSetsTestInstance<'a> {
    context: &'a Context<'a>,
    env: Env<'a>,
}

impl TestInstance for DescriptorSetsTestInstance<'_> {
    fn iterate(&mut self) -> TestOutcome {
        let queues = queues_of(self.context, self.env.p.compute);
        run_on_queues(queues, |queue, queue_family_index| {
            self.env.queue_pass(queue, queue_family_index)
        })
    }
}

/// `descriptorIndexingDescriptorSetsCreateTests` without the `non_uniform_atomics` and `misc_*` cases (see `misc_tests`); the manifest lists
/// the cases in upstream's order: the matrix, the `*_minNonUniform` cases, the `*_no_runtime_array` ones
pub fn create_descriptor_indexing_sets_tests(group: &mut TestCaseGroup) {
    for &case in ALL_DESCRIPTOR_SETS_CASE.iter() {
        group.add_child(Box::new(DescriptorSetsTestCase { case }) as Box<dyn TestCase>);
    }
}
