//! Vulkan graphics: the same scenes drawn into an offscreen image with a render pass, a pipeline per draw state and the
//! shared WGSL shaders as SPIR-V, then copied into a buffer and read back. Software devices (lavapipe, SwiftShader) are
//! accepted when there is no other, and the label says which one drew.

mod frame;
mod spirv;

use ash::vk;

use crate::scene::Scene;
use crate::verify::{Backend, Prepared};

pub(crate) const COLOR_FORMAT: vk::Format = vk::Format::R8G8B8A8_UNORM;
pub(crate) const DEPTH_FORMAT: vk::Format = vk::Format::D32_SFLOAT;

pub(crate) fn failed(what: &str) -> impl Fn(vk::Result) -> String + '_ {
    move |e| format!("{what}: {e}")
}

pub struct Session {
    _entry: ash::Entry,
    instance: ash::Instance,
    device: ash::Device,
    queue: vk::Queue,
    memory: vk::PhysicalDeviceMemoryProperties,
    pool: vk::CommandPool,
    fence: vk::Fence,
    shaders: vk::ShaderModule,
    set_layout: vk::DescriptorSetLayout,
    layout: vk::PipelineLayout,
    render_pass: vk::RenderPass,
    sampler: vk::Sampler,
    /// Nanoseconds per timestamp tick, when the queue has timestamps at all
    tick_ns: Option<f64>,
    pub label: String,
}

impl Drop for Session {
    fn drop(&mut self) {
        unsafe {
            let _ = self.device.device_wait_idle();
            self.device.destroy_sampler(self.sampler, None);
            self.device.destroy_render_pass(self.render_pass, None);
            self.device.destroy_pipeline_layout(self.layout, None);
            self.device.destroy_descriptor_set_layout(self.set_layout, None);
            self.device.destroy_shader_module(self.shaders, None);
            self.device.destroy_fence(self.fence, None);
            self.device.destroy_command_pool(self.pool, None);
            self.device.destroy_device(None);
            self.instance.destroy_instance(None);
        }
    }
}

impl Backend for Session {
    fn label(&self) -> String {
        self.label.clone()
    }

    fn prepare<'a>(&'a self, scene: &Scene) -> Result<Box<dyn Prepared + 'a>, String> {
        Ok(Box::new(frame::Frame::new(self, scene)?))
    }
}

impl Session {
    pub fn open() -> Result<Self, String> {
        unsafe {
            let entry = ash::Entry::load().map_err(|e| format!("no Vulkan loader: {e}"))?;
            let app = vk::ApplicationInfo::default()
                .application_name(c"hodow render")
                .api_version(vk::make_api_version(0, 1, 1, 0));
            let instance = entry
                .create_instance(&vk::InstanceCreateInfo::default().application_info(&app), None)
                .map_err(failed("vkCreateInstance"))?;
            Self::with_instance(entry, instance.clone()).inspect_err(|_| instance.destroy_instance(None))
        }
    }

    unsafe fn with_instance(entry: ash::Entry, instance: ash::Instance) -> Result<Self, String> {
        unsafe {
            let devices = instance
                .enumerate_physical_devices()
                .map_err(failed("vkEnumeratePhysicalDevices"))?;
            let pd = devices
                .iter()
                .copied()
                .find(|&pd| instance.get_physical_device_properties(pd).device_type != vk::PhysicalDeviceType::CPU)
                .or_else(|| devices.first().copied())
                .ok_or("no Vulkan device")?;
            let props = instance.get_physical_device_properties(pd);
            let families = instance.get_physical_device_queue_family_properties(pd);
            let family = families
                .iter()
                .position(|q| q.queue_flags.contains(vk::QueueFlags::GRAPHICS))
                .ok_or("no graphics queue")? as u32;
            let tick_ns = (families[family as usize].timestamp_valid_bits > 0 && props.limits.timestamp_period > 0.0)
                .then_some(f64::from(props.limits.timestamp_period));
            let priorities = [1.0_f32];
            let queues = [vk::DeviceQueueCreateInfo::default()
                .queue_family_index(family)
                .queue_priorities(&priorities)];
            let device = instance
                .create_device(pd, &vk::DeviceCreateInfo::default().queue_create_infos(&queues), None)
                .map_err(failed("vkCreateDevice"))?;
            let v = props.api_version;
            let name = props
                .device_name_as_c_str()
                .map_or_else(|_| String::new(), |s| s.to_string_lossy().into_owned());
            let label = format!(
                "{name}, Vulkan {}.{}.{}, driver {:#x}",
                vk::api_version_major(v),
                vk::api_version_minor(v),
                vk::api_version_patch(v),
                props.driver_version
            );
            let queue = device.get_device_queue(family, 0);
            let memory = instance.get_physical_device_memory_properties(pd);
            // Handles are filled in as they are made, so `Drop` of the half-built session cleans up after a failure
            let mut session = Self {
                _entry: entry,
                instance,
                device,
                queue,
                memory,
                pool: vk::CommandPool::null(),
                fence: vk::Fence::null(),
                shaders: vk::ShaderModule::null(),
                set_layout: vk::DescriptorSetLayout::null(),
                layout: vk::PipelineLayout::null(),
                render_pass: vk::RenderPass::null(),
                sampler: vk::Sampler::null(),
                tick_ns,
                label,
            };
            session.create_objects(family)?;
            Ok(session)
        }
    }

    unsafe fn create_objects(&mut self, family: u32) -> Result<(), String> {
        unsafe {
            let d = &self.device;
            self.pool = d
                .create_command_pool(
                    &vk::CommandPoolCreateInfo::default()
                        .queue_family_index(family)
                        .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER),
                    None,
                )
                .map_err(failed("vkCreateCommandPool"))?;
            self.fence = d
                .create_fence(&vk::FenceCreateInfo::default(), None)
                .map_err(failed("vkCreateFence"))?;
            let words = spirv::module()?;
            self.shaders = d
                .create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&words), None)
                .map_err(failed("vkCreateShaderModule"))?;
            let bindings = [
                vk::DescriptorSetLayoutBinding::default()
                    .binding(0)
                    .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                    .descriptor_count(1)
                    .stage_flags(vk::ShaderStageFlags::FRAGMENT),
                vk::DescriptorSetLayoutBinding::default()
                    .binding(1)
                    .descriptor_type(vk::DescriptorType::SAMPLER)
                    .descriptor_count(1)
                    .stage_flags(vk::ShaderStageFlags::FRAGMENT),
            ];
            self.set_layout = d
                .create_descriptor_set_layout(&vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings), None)
                .map_err(failed("vkCreateDescriptorSetLayout"))?;
            let set_layouts = [self.set_layout];
            self.layout = d
                .create_pipeline_layout(&vk::PipelineLayoutCreateInfo::default().set_layouts(&set_layouts), None)
                .map_err(failed("vkCreatePipelineLayout"))?;
            self.sampler = d
                .create_sampler(
                    &vk::SamplerCreateInfo::default()
                        .mag_filter(vk::Filter::NEAREST)
                        .min_filter(vk::Filter::NEAREST)
                        .mipmap_mode(vk::SamplerMipmapMode::NEAREST)
                        .address_mode_u(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                        .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                        .address_mode_w(vk::SamplerAddressMode::CLAMP_TO_EDGE),
                    None,
                )
                .map_err(failed("vkCreateSampler"))?;
            self.render_pass = self.create_render_pass()?;
            Ok(())
        }
    }

    unsafe fn create_render_pass(&self) -> Result<vk::RenderPass, String> {
        let attachments = [
            vk::AttachmentDescription::default()
                .format(COLOR_FORMAT)
                .samples(vk::SampleCountFlags::TYPE_1)
                .load_op(vk::AttachmentLoadOp::CLEAR)
                .store_op(vk::AttachmentStoreOp::STORE)
                .initial_layout(vk::ImageLayout::UNDEFINED)
                .final_layout(vk::ImageLayout::TRANSFER_SRC_OPTIMAL),
            vk::AttachmentDescription::default()
                .format(DEPTH_FORMAT)
                .samples(vk::SampleCountFlags::TYPE_1)
                .load_op(vk::AttachmentLoadOp::CLEAR)
                .store_op(vk::AttachmentStoreOp::DONT_CARE)
                .initial_layout(vk::ImageLayout::UNDEFINED)
                .final_layout(vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL),
        ];
        let color = [vk::AttachmentReference::default()
            .attachment(0)
            .layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)];
        let depth = vk::AttachmentReference::default()
            .attachment(1)
            .layout(vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL);
        let subpasses = [vk::SubpassDescription::default()
            .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
            .color_attachments(&color)
            .depth_stencil_attachment(&depth)];
        unsafe {
            self.device
                .create_render_pass(
                    &vk::RenderPassCreateInfo::default()
                        .attachments(&attachments)
                        .subpasses(&subpasses),
                    None,
                )
                .map_err(failed("vkCreateRenderPass"))
        }
    }

    /// A memory type with all of `required`, preferring one that also has `preferred`
    fn memory_type(
        &self,
        bits: u32,
        required: vk::MemoryPropertyFlags,
        preferred: vk::MemoryPropertyFlags,
    ) -> Option<u32> {
        let types = &self.memory.memory_types[..self.memory.memory_type_count as usize];
        let fits = |want: vk::MemoryPropertyFlags| {
            types
                .iter()
                .enumerate()
                .find(|(i, t)| bits & (1 << i) != 0 && t.property_flags.contains(want))
                .map(|(i, _)| i as u32)
        };
        fits(required | preferred).or_else(|| fits(required))
    }

    unsafe fn submit(&self, cb: vk::CommandBuffer) -> Result<(), String> {
        unsafe {
            let cbs = [cb];
            self.device
                .queue_submit(
                    self.queue,
                    &[vk::SubmitInfo::default().command_buffers(&cbs)],
                    self.fence,
                )
                .map_err(failed("vkQueueSubmit"))?;
            self.device
                .wait_for_fences(&[self.fence], true, u64::MAX)
                .map_err(failed("vkWaitForFences"))?;
            self.device.reset_fences(&[self.fence]).map_err(failed("vkResetFences"))
        }
    }

    unsafe fn begin_one_time(&self) -> Result<vk::CommandBuffer, String> {
        unsafe {
            let cb = self
                .device
                .allocate_command_buffers(
                    &vk::CommandBufferAllocateInfo::default()
                        .command_pool(self.pool)
                        .level(vk::CommandBufferLevel::PRIMARY)
                        .command_buffer_count(1),
                )
                .map_err(failed("vkAllocateCommandBuffers"))?[0];
            self.device
                .begin_command_buffer(
                    cb,
                    &vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
                )
                .map_err(failed("vkBeginCommandBuffer"))?;
            Ok(cb)
        }
    }

    unsafe fn end_and_submit(&self, cb: vk::CommandBuffer) -> Result<(), String> {
        unsafe {
            let ended = self.device.end_command_buffer(cb).map_err(failed("vkEndCommandBuffer"));
            let done = ended.and_then(|()| self.submit(cb));
            self.device.free_command_buffers(self.pool, &[cb]);
            done
        }
    }
}
