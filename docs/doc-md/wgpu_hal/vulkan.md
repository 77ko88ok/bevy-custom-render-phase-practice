**wgpu_hal > vulkan**

# Module: vulkan

## Contents

**Modules**

- [`conv`](#conv)

**Structs**

- [`AccelerationStructure`](#accelerationstructure)
- [`Adapter`](#adapter)
- [`Api`](#api)
- [`BindGroup`](#bindgroup)
- [`BindGroupLayout`](#bindgrouplayout)
- [`Buffer`](#buffer)
- [`CommandBuffer`](#commandbuffer)
- [`CommandEncoder`](#commandencoder)
- [`ComputePipeline`](#computepipeline)
- [`CreateDeviceCallbackArgs`](#createdevicecallbackargs) - Arguments to the [`CreateDeviceCallback`].
- [`CreateInstanceCallbackArgs`](#createinstancecallbackargs) - Arguments to the [`CreateInstanceCallback`].
- [`DebugUtilsCreateInfo`](#debugutilscreateinfo)
- [`DebugUtilsMessengerUserData`](#debugutilsmessengeruserdata) - User data needed by `instance::debug_utils_messenger_callback`.
- [`Device`](#device)
- [`FencePool`](#fencepool)
- [`Instance`](#instance)
- [`InstanceShared`](#instanceshared)
- [`PipelineCache`](#pipelinecache)
- [`PipelineLayout`](#pipelinelayout)
- [`QuerySet`](#queryset)
- [`Queue`](#queue)
- [`RayTracingPipeline`](#raytracingpipeline)
- [`RenderPipeline`](#renderpipeline)
- [`Sampler`](#sampler)
- [`Surface`](#surface)
- [`SurfaceTexture`](#surfacetexture)
- [`Texture`](#texture)
- [`TextureView`](#textureview)
- [`Workarounds`](#workarounds) - Workaround flags.

**Enums**

- [`Fence`](#fence) - The [`Api::Fence`] type for [`vulkan::Api`].
- [`ShaderModule`](#shadermodule)
- [`TextureMemory`](#texturememory)

**Type Aliases**

- [`CreateDeviceCallback`](#createdevicecallback) - Callback to allow changing the vulkan device creation parameters.
- [`CreateInstanceCallback`](#createinstancecallback) - Callback to allow changing the vulkan instance creation parameters.

---

## wgpu_hal::vulkan::AccelerationStructure

*Struct*

**Traits:** DynAccelerationStructure

**Trait Implementations:**

- **DynResource**
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::vulkan::Adapter

*Struct*

**Methods:**

- `fn raw_physical_device(self: &Self) -> vk::PhysicalDevice`
- `fn get_physical_device_features(self: &Self) -> &PhysicalDeviceFeatures`
- `fn physical_device_capabilities(self: &Self) -> &PhysicalDeviceProperties`
- `fn shared_instance(self: &Self) -> &super::InstanceShared`
- `fn required_device_extensions(self: &Self, features: wgt::Features) -> Vec<&'static CStr>`
- `fn physical_device_features(self: &Self, enabled_extensions: &[&'static CStr], features: wgt::Features) -> PhysicalDeviceFeatures` - Create a `PhysicalDeviceFeatures` for opening a logical device with
- `fn device_from_raw(self: &Self, raw_device: ash::Device, drop_callback: Option<crate::DropCallback>, enabled_extensions: &[&'static CStr], features: wgt::Features, limits: &wgt::Limits, memory_hints: &wgt::MemoryHints, family_index: u32, queue_index: u32) -> Result<crate::OpenDevice<super::Api>, crate::DeviceError>` - # Safety
- `fn texture_format_as_raw(self: &Self, texture_format: wgt::TextureFormat) -> vk::Format`
- `fn open_with_callback<'a>(self: &Self, features: wgt::Features, limits: &wgt::Limits, memory_hints: &wgt::MemoryHints, callback: Option<Box<super::CreateDeviceCallback<'a>>>) -> Result<crate::OpenDevice<super::Api>, crate::DeviceError>` - # Safety:

**Trait Implementations:**

- **Adapter**
  - `fn open(self: &Self, features: wgt::Features, limits: &wgt::Limits, memory_hints: &wgt::MemoryHints) -> Result<crate::OpenDevice<super::Api>, crate::DeviceError>`
  - `fn texture_format_capabilities(self: &Self, format: wgt::TextureFormat) -> crate::TextureFormatCapabilities`
  - `fn surface_capabilities(self: &Self, surface: &super::Surface) -> Option<crate::SurfaceCapabilities>`
  - `fn surface_display_hdr_info(self: &Self, surface: &super::Surface) -> Option<wgt::DisplayHdrInfo>`
  - `fn get_presentation_timestamp(self: &Self) -> wgt::PresentationTimestamp`
  - `fn get_ordered_buffer_usages(self: &Self) -> wgt::BufferUses`
  - `fn get_ordered_texture_usages(self: &Self) -> wgt::TextureUses`
- **DynResource**
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::vulkan::Api

*Struct*

**Unit Struct**

**Traits:** Api

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::vulkan::BindGroup

*Struct*

**Traits:** DynBindGroup

**Trait Implementations:**

- **DynResource**
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::vulkan::BindGroupLayout

*Struct*

**Traits:** DynBindGroupLayout

**Trait Implementations:**

- **DynResource**
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::vulkan::Buffer

*Struct*

**Methods:**

- `fn from_raw(vk_buffer: vk::Buffer) -> Self` - # Safety
- `fn from_raw_externally_owned(vk_buffer: vk::Buffer, drop_callback: crate::DropCallback) -> Self` - # Safety
- `fn from_raw_managed(vk_buffer: vk::Buffer, memory: vk::DeviceMemory, offset: u64, size: u64) -> Self` - # Safety
- `fn raw_handle(self: &Self) -> vk::Buffer` - # Safety

**Traits:** DynBuffer

**Trait Implementations:**

- **DynResource**
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::vulkan::CommandBuffer

*Struct*

**Traits:** DynCommandBuffer

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **DynResource**
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`



## wgpu_hal::vulkan::CommandEncoder

*Struct*

**Methods:**

- `fn raw_handle(self: &Self) -> vk::CommandBuffer` - # Safety

**Trait Implementations:**

- **CommandEncoder**
  - `fn begin_encoding(self: & mut Self, label: crate::Label) -> Result<(), crate::DeviceError>`
  - `fn end_encoding(self: & mut Self) -> Result<super::CommandBuffer, crate::DeviceError>`
  - `fn discard_encoding(self: & mut Self)`
  - `fn reset_all<I>(self: & mut Self, cmd_bufs: I)`
  - `fn transition_buffers<'a, T>(self: & mut Self, barriers: T)`
  - `fn transition_textures<'a, T>(self: & mut Self, barriers: T)`
  - `fn clear_buffer(self: & mut Self, buffer: &super::Buffer, range: crate::MemoryRange)`
  - `fn copy_buffer_to_buffer<T>(self: & mut Self, src: &super::Buffer, dst: &super::Buffer, regions: T)`
  - `fn copy_texture_to_texture<T>(self: & mut Self, src: &super::Texture, src_usage: wgt::TextureUses, dst: &super::Texture, regions: T)`
  - `fn copy_buffer_to_texture<T>(self: & mut Self, src: &super::Buffer, dst: &super::Texture, regions: T)`
  - `fn copy_texture_to_buffer<T>(self: & mut Self, src: &super::Texture, src_usage: wgt::TextureUses, dst: &super::Buffer, regions: T)`
  - `fn begin_query(self: & mut Self, set: &super::QuerySet, index: u32)`
  - `fn end_query(self: & mut Self, set: &super::QuerySet, index: u32)`
  - `fn write_timestamp(self: & mut Self, set: &super::QuerySet, index: u32)`
  - `fn read_acceleration_structure_compact_size(self: & mut Self, acceleration_structure: &super::AccelerationStructure, buffer: &super::Buffer)`
  - `fn reset_queries(self: & mut Self, set: &super::QuerySet, range: Range<u32>)`
  - `fn copy_query_results(self: & mut Self, set: &super::QuerySet, range: Range<u32>, buffer: &super::Buffer, offset: wgt::BufferAddress, stride: wgt::BufferSize)`
  - `fn build_acceleration_structures<'a, T>(self: & mut Self, descriptor_count: u32, descriptors: T)`
  - `fn place_acceleration_structure_barrier(self: & mut Self, barrier: crate::AccelerationStructureBarrier)`
  - `fn set_acceleration_structure_dependencies(_command_buffers: &[&super::CommandBuffer], _dependencies: &[&super::AccelerationStructure])`
  - `fn begin_render_pass(self: & mut Self, desc: &crate::RenderPassDescriptor<super::QuerySet, super::TextureView>) -> Result<(), crate::DeviceError>`
  - `fn end_render_pass(self: & mut Self)`
  - `fn set_bind_group(self: & mut Self, layout: &super::PipelineLayout, index: u32, group: &super::BindGroup, dynamic_offsets: &[wgt::DynamicOffset])`
  - `fn set_immediates(self: & mut Self, layout: &super::PipelineLayout, offset_bytes: u32, data: &[u32])`
  - `fn insert_debug_marker(self: & mut Self, label: &str)`
  - `fn begin_debug_marker(self: & mut Self, group_label: &str)`
  - `fn end_debug_marker(self: & mut Self)`
  - `fn set_render_pipeline(self: & mut Self, pipeline: &super::RenderPipeline)`
  - `fn set_index_buffer<'a>(self: & mut Self, binding: crate::BufferBinding<'a, super::Buffer>, format: wgt::IndexFormat)`
  - `fn set_vertex_buffer<'a>(self: & mut Self, index: u32, binding: crate::BufferBinding<'a, super::Buffer>)`
  - `fn set_viewport(self: & mut Self, rect: &crate::Rect<f32>, depth_range: Range<f32>)`
  - `fn set_scissor_rect(self: & mut Self, rect: &crate::Rect<u32>)`
  - `fn set_stencil_reference(self: & mut Self, value: u32)`
  - `fn set_blend_constants(self: & mut Self, color: &[f32; 4])`
  - `fn draw(self: & mut Self, first_vertex: u32, vertex_count: u32, first_instance: u32, instance_count: u32)`
  - `fn draw_indexed(self: & mut Self, first_index: u32, index_count: u32, base_vertex: i32, first_instance: u32, instance_count: u32)`
  - `fn draw_mesh_tasks(self: & mut Self, group_count_x: u32, group_count_y: u32, group_count_z: u32)`
  - `fn draw_indirect(self: & mut Self, buffer: &super::Buffer, offset: wgt::BufferAddress, draw_count: u32)`
  - `fn draw_indexed_indirect(self: & mut Self, buffer: &super::Buffer, offset: wgt::BufferAddress, draw_count: u32)`
  - `fn draw_mesh_tasks_indirect(self: & mut Self, buffer: &<<Self as >::A as crate::Api>::Buffer, offset: wgt::BufferAddress, draw_count: u32)`
  - `fn draw_indirect_count(self: & mut Self, buffer: &super::Buffer, offset: wgt::BufferAddress, count_buffer: &super::Buffer, count_offset: wgt::BufferAddress, max_count: u32)`
  - `fn draw_indexed_indirect_count(self: & mut Self, buffer: &super::Buffer, offset: wgt::BufferAddress, count_buffer: &super::Buffer, count_offset: wgt::BufferAddress, max_count: u32)`
  - `fn draw_mesh_tasks_indirect_count(self: & mut Self, buffer: &<<Self as >::A as crate::Api>::Buffer, offset: wgt::BufferAddress, count_buffer: &super::Buffer, count_offset: wgt::BufferAddress, max_count: u32)`
  - `fn begin_compute_pass(self: & mut Self, desc: &crate::ComputePassDescriptor<super::QuerySet>)`
  - `fn end_compute_pass(self: & mut Self)`
  - `fn set_compute_pipeline(self: & mut Self, pipeline: &super::ComputePipeline)`
  - `fn dispatch_workgroups(self: & mut Self, count: [u32; 3])`
  - `fn dispatch_workgroups_indirect(self: & mut Self, buffer: &super::Buffer, offset: wgt::BufferAddress)`
  - `fn begin_ray_tracing_pass(self: & mut Self, desc: &crate::RayTracingPassDescriptor)`
  - `fn end_ray_tracing_pass(self: & mut Self)`
  - `fn trace_rays(self: & mut Self, count: [u32; 3], ray_generation_group_data: crate::PipelineGroupData<super::Buffer>, miss_group_data: crate::PipelineGroupData<super::Buffer>, intersection_group_data: crate::PipelineGroupData<super::Buffer>)`
  - `fn set_ray_tracing_pipeline(self: & mut Self, pipeline: &super::RayTracingPipeline)`
  - `fn copy_acceleration_structure_to_acceleration_structure(self: & mut Self, src: &super::AccelerationStructure, dst: &super::AccelerationStructure, copy: wgt::AccelerationStructureCopy)`
- **DynResource**
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
- **Drop**
  - `fn drop(self: & mut Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## wgpu_hal::vulkan::ComputePipeline

*Struct*

**Traits:** DynComputePipeline

**Trait Implementations:**

- **DynResource**
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::vulkan::CreateDeviceCallback

*Type Alias*: `dyn FnOnce`

Callback to allow changing the vulkan device creation parameters.

# Safety:
- If you want to add extensions, add the to the `Vec<'static CStr>` not the create info,
  as the create info value will be overwritten.
- Callback must not remove features.
- Callback must not change anything to what the instance does not support.



## wgpu_hal::vulkan::CreateDeviceCallbackArgs

*Struct*

Arguments to the [`CreateDeviceCallback`].

**Generic Parameters:**
- 'arg
- 'pnext
- 'this

**Fields:**
- `extensions: &'arg  mut alloc::vec::Vec<&'static core::ffi::CStr>` - The extensions to enable for the device. You must not remove anything from this list,
- `device_features: &'arg  mut PhysicalDeviceFeatures` - The physical device features to enable. You may enable features, but must not disable any.
- `queue_create_infos: &'arg  mut alloc::vec::Vec<vk::DeviceQueueCreateInfo<'pnext>>` - The queue create infos for the device. You may add or modify queue create infos as needed.
- `create_info: &'arg  mut vk::DeviceCreateInfo<'pnext>` - The create info for the device. You may add or modify things in the pnext chain, but

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::vulkan::CreateInstanceCallback

*Type Alias*: `dyn FnOnce`

Callback to allow changing the vulkan instance creation parameters.

# Safety:
- If you want to add extensions, add the to the `Vec<'static CStr>` not the create info,
  as the create info value will be overwritten.
- Callback must not remove features.
- Callback must not change anything to what the instance does not support.



## wgpu_hal::vulkan::CreateInstanceCallbackArgs

*Struct*

Arguments to the [`CreateInstanceCallback`].

**Generic Parameters:**
- 'arg
- 'pnext
- 'this

**Fields:**
- `extensions: &'arg  mut alloc::vec::Vec<&'static core::ffi::CStr>` - The extensions to enable for the instance. You must not remove anything from this list,
- `create_info: &'arg  mut vk::InstanceCreateInfo<'pnext>` - The create info for the instance. You may add or modify things in the pnext chain, but
- `entry: &'arg ash::Entry` - Vulkan entry point.



## wgpu_hal::vulkan::DebugUtilsCreateInfo

*Struct*

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::vulkan::DebugUtilsMessengerUserData

*Struct*

User data needed by `instance::debug_utils_messenger_callback`.

When we create the [`vk::DebugUtilsMessengerEXT`], the `pUserData`
pointer refers to one of these values.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::vulkan::Device

*Struct*

**Methods:**

- `fn texture_from_raw(self: &Self, vk_image: vk::Image, desc: &crate::TextureDescriptor, drop_callback: Option<crate::DropCallback>, memory: super::TextureMemory) -> super::Texture` - # Safety
- `fn texture_from_d3d11_shared_handle(self: &Self, d3d11_shared_handle: windows::Win32::Foundation::HANDLE, desc: &crate::TextureDescriptor) -> Result<super::Texture, crate::DeviceError>` - # Safety
- `fn queue_family_index(self: &Self) -> u32` - Returns the queue family index of the device's internal queue.
- `fn queue_index(self: &Self) -> u32`
- `fn raw_device(self: &Self) -> &ash::Device`
- `fn raw_physical_device(self: &Self) -> vk::PhysicalDevice`
- `fn raw_queue(self: &Self) -> vk::Queue`
- `fn enabled_device_extensions(self: &Self) -> &[&'static CStr]`
- `fn shared_instance(self: &Self) -> &super::InstanceShared`

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Device**
  - `fn create_buffer(self: &Self, desc: &crate::BufferDescriptor) -> Result<super::Buffer, crate::DeviceError>`
  - `fn destroy_buffer(self: &Self, buffer: super::Buffer)`
  - `fn add_raw_buffer(self: &Self, _buffer: &super::Buffer)`
  - `fn map_buffer(self: &Self, buffer: &super::Buffer, range: crate::MemoryRange) -> Result<crate::BufferMapping, crate::DeviceError>`
  - `fn unmap_buffer(self: &Self, buffer: &super::Buffer)`
  - `fn flush_mapped_ranges<I>(self: &Self, buffer: &super::Buffer, ranges: I)`
  - `fn invalidate_mapped_ranges<I>(self: &Self, buffer: &super::Buffer, ranges: I)`
  - `fn create_texture(self: &Self, desc: &crate::TextureDescriptor) -> Result<super::Texture, crate::DeviceError>`
  - `fn destroy_texture(self: &Self, texture: super::Texture)`
  - `fn add_raw_texture(self: &Self, _texture: &super::Texture)`
  - `fn create_texture_view(self: &Self, texture: &super::Texture, desc: &crate::TextureViewDescriptor) -> Result<super::TextureView, crate::DeviceError>`
  - `fn destroy_texture_view(self: &Self, view: super::TextureView)`
  - `fn create_sampler(self: &Self, desc: &crate::SamplerDescriptor) -> Result<super::Sampler, crate::DeviceError>`
  - `fn destroy_sampler(self: &Self, sampler: super::Sampler)`
  - `fn create_command_encoder(self: &Self, desc: &crate::CommandEncoderDescriptor<super::Queue>) -> Result<super::CommandEncoder, crate::DeviceError>`
  - `fn create_bind_group_layout(self: &Self, desc: &crate::BindGroupLayoutDescriptor) -> Result<super::BindGroupLayout, crate::DeviceError>`
  - `fn destroy_bind_group_layout(self: &Self, bg_layout: super::BindGroupLayout)`
  - `fn create_pipeline_layout(self: &Self, desc: &crate::PipelineLayoutDescriptor<super::BindGroupLayout>) -> Result<super::PipelineLayout, crate::DeviceError>`
  - `fn destroy_pipeline_layout(self: &Self, pipeline_layout: super::PipelineLayout)`
  - `fn create_bind_group(self: &Self, desc: &crate::BindGroupDescriptor<super::BindGroupLayout, super::Buffer, super::Sampler, super::TextureView, super::AccelerationStructure>) -> Result<super::BindGroup, crate::DeviceError>`
  - `fn destroy_bind_group(self: &Self, group: super::BindGroup)`
  - `fn create_shader_module(self: &Self, desc: &crate::ShaderModuleDescriptor, shader: crate::ShaderInput) -> Result<super::ShaderModule, crate::ShaderError>`
  - `fn destroy_shader_module(self: &Self, module: super::ShaderModule)`
  - `fn create_render_pipeline(self: &Self, desc: &crate::RenderPipelineDescriptor<super::PipelineLayout, super::ShaderModule, super::PipelineCache>) -> Result<super::RenderPipeline, crate::PipelineError>`
  - `fn destroy_render_pipeline(self: &Self, pipeline: super::RenderPipeline)`
  - `fn create_compute_pipeline(self: &Self, desc: &crate::ComputePipelineDescriptor<super::PipelineLayout, super::ShaderModule, super::PipelineCache>) -> Result<super::ComputePipeline, crate::PipelineError>`
  - `fn destroy_compute_pipeline(self: &Self, pipeline: super::ComputePipeline)`
  - `fn create_ray_tracing_pipeline(self: &Self, desc: &crate::RayTracingPipelineDescriptor<super::PipelineLayout, super::ShaderModule, super::PipelineCache>) -> Result<super::RayTracingPipeline, crate::PipelineError>`
  - `fn destroy_ray_tracing_pipeline(self: &Self, pipeline: super::RayTracingPipeline)`
  - `fn get_raytracing_pipeline_group_data(self: &Self, pipeline: &super::RayTracingPipeline, groups: core::ops::Range<u32>) -> Result<Vec<u8>, crate::DeviceError>`
  - `fn create_pipeline_cache(self: &Self, desc: &crate::PipelineCacheDescriptor) -> Result<super::PipelineCache, crate::PipelineCacheError>`
  - `fn pipeline_cache_validation_key(self: &Self) -> Option<[u8; 16]>`
  - `fn destroy_pipeline_cache(self: &Self, cache: super::PipelineCache)`
  - `fn create_query_set(self: &Self, desc: &wgt::QuerySetDescriptor<crate::Label>) -> Result<super::QuerySet, crate::DeviceError>`
  - `fn destroy_query_set(self: &Self, set: super::QuerySet)`
  - `fn create_fence(self: &Self) -> Result<super::Fence, crate::DeviceError>`
  - `fn destroy_fence(self: &Self, fence: super::Fence)`
  - `fn get_fence_value(self: &Self, fence: &super::Fence) -> Result<crate::FenceValue, crate::DeviceError>`
  - `fn wait(self: &Self, fence: &super::Fence, wait_value: crate::FenceValue, timeout: Option<Duration>) -> Result<bool, crate::DeviceError>`
  - `fn start_graphics_debugger_capture(self: &Self) -> bool`
  - `fn stop_graphics_debugger_capture(self: &Self)`
  - `fn pipeline_cache_get_data(self: &Self, cache: &super::PipelineCache) -> Option<Vec<u8>>`
  - `fn get_acceleration_structure_build_sizes<'a>(self: &Self, desc: &crate::GetAccelerationStructureBuildSizesDescriptor<'a, super::Buffer>) -> crate::AccelerationStructureBuildSizes`
  - `fn get_acceleration_structure_device_address(self: &Self, acceleration_structure: &super::AccelerationStructure) -> wgt::BufferAddress`
  - `fn create_acceleration_structure(self: &Self, desc: &crate::AccelerationStructureDescriptor) -> Result<super::AccelerationStructure, crate::DeviceError>`
  - `fn destroy_acceleration_structure(self: &Self, acceleration_structure: super::AccelerationStructure)`
  - `fn get_internal_counters(self: &Self) -> wgt::HalCounters`
  - `fn generate_allocator_report(self: &Self) -> Option<wgt::AllocatorReport>`
  - `fn tlas_instance_to_bytes(self: &Self, instance: TlasInstance) -> Vec<u8>`
  - `fn check_if_oom(self: &Self) -> Result<(), crate::DeviceError>`
- **DynResource**
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`



## wgpu_hal::vulkan::Fence

*Enum*

The [`Api::Fence`] type for [`vulkan::Api`].

This is an `enum` because there are two possible implementations of
`wgpu-hal` fences on Vulkan: Vulkan fences, which work on any version of
Vulkan, and Vulkan timeline semaphores, which are easier and cheaper but
require non-1.0 features.

[`Device::create_fence`] returns a [`TimelineSemaphore`] if
[`VK_KHR_timeline_semaphore`] is available and enabled, and a [`FencePool`]
otherwise.

[`Api::Fence`]: crate::Api::Fence
[`vulkan::Api`]: Api
[`Device::create_fence`]: crate::Device::create_fence
[`TimelineSemaphore`]: Fence::TimelineSemaphore
[`VK_KHR_timeline_semaphore`]: https://registry.khronos.org/vulkan/specs/1.3-extensions/html/vkspec.html#VK_KHR_timeline_semaphore
[`FencePool`]: Fence::FencePool

**Variants:**
- `TimelineSemaphore(vk::Semaphore)` - A Vulkan [timeline semaphore].
- `FencePool(parking_lot::RwLock<FencePool>)` - A collection of Vulkan [fence]s, each associated with a [`FenceValue`].

**Traits:** DynFence

**Trait Implementations:**

- **DynResource**
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::vulkan::FencePool

*Struct*

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::vulkan::Instance

*Struct*

**Methods:**

- `fn shared_instance(self: &Self) -> &super::InstanceShared`
- `fn desired_extensions(entry: &ash::Entry, _instance_api_version: u32, flags: wgt::InstanceFlags) -> Result<Vec<&'static CStr>, crate::InstanceError>` - Return the instance extension names wgpu would like to enable.
- `fn from_raw(entry: ash::Entry, raw_instance: ash::Instance, instance_api_version: u32, android_sdk_version: u32, debug_utils_create_info: Option<super::DebugUtilsCreateInfo>, extensions: Vec<&'static CStr>, flags: wgt::InstanceFlags, memory_budget_thresholds: wgt::MemoryBudgetThresholds, has_nv_optimus: bool, drop_callback: Option<crate::DropCallback>) -> Result<Self, crate::InstanceError>` - # Safety
- `fn init_with_callback(desc: &crate::InstanceDescriptor, callback: Option<Box<super::CreateInstanceCallback>>) -> Result<Self, crate::InstanceError>` - `Instance::init` but with a callback.
- `fn expose_adapter(self: &Self, phd: vk::PhysicalDevice) -> Option<crate::ExposedAdapter<super::Api>>`

**Trait Implementations:**

- **Instance**
  - `fn init(desc: &crate::InstanceDescriptor) -> Result<Self, crate::InstanceError>`
  - `fn create_surface(self: &Self, display_handle: raw_window_handle::RawDisplayHandle, window_handle: raw_window_handle::RawWindowHandle) -> Result<super::Surface, crate::InstanceError>`
  - `fn enumerate_adapters(self: &Self, _surface_hint: Option<&super::Surface>) -> Vec<crate::ExposedAdapter<super::Api>>`
- **DynResource**
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::vulkan::InstanceShared

*Struct*

**Methods:**

- `fn entry(self: &Self) -> &ash::Entry`
- `fn raw_instance(self: &Self) -> &ash::Instance`
- `fn instance_api_version(self: &Self) -> u32`
- `fn extensions(self: &Self) -> &[&'static CStr]`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Drop**
  - `fn drop(self: & mut Self)`



## wgpu_hal::vulkan::PipelineCache

*Struct*

**Traits:** DynPipelineCache

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **DynResource**
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`



## wgpu_hal::vulkan::PipelineLayout

*Struct*

**Traits:** DynPipelineLayout

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **DynResource**
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`



## wgpu_hal::vulkan::QuerySet

*Struct*

**Traits:** DynQuerySet

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **DynResource**
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`



## wgpu_hal::vulkan::Queue

*Struct*

**Methods:**

- `fn raw_device(self: &Self) -> &ash::Device`
- `fn add_signal_semaphore(self: &Self, semaphore: vk::Semaphore, semaphore_value: Option<u64>)`
- `fn remove_signal_semaphore(self: &Self, semaphore: vk::Semaphore) -> bool` - Remove `semaphore` from the pending signal list if it is still present.
- `fn add_wait_semaphore(self: &Self, semaphore: vk::Semaphore, semaphore_value: Option<u64>, stage: vk::PipelineStageFlags)` - Stage a semaphore wait on the next [`crate::Queue::submit`] call.
- `fn remove_wait_semaphore(self: &Self, semaphore: vk::Semaphore) -> bool` - Remove `semaphore` from the pending wait list if it is still present.
- `fn as_raw(self: &Self) -> vk::Queue`

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Queue**
  - `fn submit(self: &Self, command_buffers: &[&CommandBuffer], surface_textures: &[&SurfaceTexture], (signal_fence, signal_value): (&Fence, crate::FenceValue)) -> Result<(), crate::DeviceError>`
  - `fn present(self: &Self, surface: &Surface, texture: SurfaceTexture) -> Result<(), crate::SurfaceError>`
  - `fn get_timestamp_period(self: &Self) -> f32`
  - `fn wait_for_idle(self: &Self) -> Result<(), crate::DeviceError>`
- **DynResource**
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## wgpu_hal::vulkan::RayTracingPipeline

*Struct*

**Traits:** DynRayTracingPipeline

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **DynResource**
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`



## wgpu_hal::vulkan::RenderPipeline

*Struct*

**Traits:** DynRenderPipeline

**Trait Implementations:**

- **DynResource**
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::vulkan::Sampler

*Struct*

**Traits:** DynSampler

**Trait Implementations:**

- **DynResource**
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::vulkan::ShaderModule

*Enum*

**Variants:**
- `Raw(vk::ShaderModule)`
- `Intermediate{ naga_shader: crate::NagaShader, runtime_checks: wgt::ShaderRuntimeChecks }`

**Traits:** DynShaderModule

**Trait Implementations:**

- **DynResource**
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::vulkan::Surface

*Struct*

**Methods:**

- `fn raw_native_handle(self: &Self) -> Option<vk::SurfaceKHR>` - Returns the raw Vulkan surface handle.
- `fn raw_native_swapchain(self: &Self) -> Option<vk::SwapchainKHR>` - Get the raw Vulkan swapchain associated with this surface.
- `fn set_next_present_time(self: &Self, present_timing: vk::PresentTimeGOOGLE)` - Set the present timing information which will be used for the next [presentation](crate::Queue::present()) of this surface,

**Trait Implementations:**

- **Surface**
  - `fn configure(self: &Self, device: &super::Device, config: &crate::SurfaceConfiguration) -> Result<(), crate::SurfaceError>`
  - `fn unconfigure(self: &Self, device: &super::Device)`
  - `fn acquire_texture(self: &Self, timeout: Option<core::time::Duration>, fence: &super::Fence) -> Result<crate::AcquiredSurfaceTexture<super::Api>, crate::SurfaceError>`
  - `fn discard_texture(self: &Self, texture: super::SurfaceTexture)`
- **DynResource**
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`



## wgpu_hal::vulkan::SurfaceTexture

*Struct*

**Traits:** DynSurfaceTexture

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Borrow**
  - `fn borrow(self: &Self) -> &Texture`
- **Borrow**
  - `fn borrow(self: &Self) -> &dyn crate::DynTexture`
- **DynResource**
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`



## wgpu_hal::vulkan::Texture

*Struct*

**Methods:**

- `fn raw_handle(self: &Self) -> vk::Image` - # Safety
- `fn memory(self: &Self) -> &TextureMemory` - # Safety

**Traits:** DynTexture

**Trait Implementations:**

- **DynResource**
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::vulkan::TextureMemory

*Enum*

**Variants:**
- `Allocation(gpu_allocator::vulkan::Allocation)`
- `Dedicated(vk::DeviceMemory)`
- `External`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::vulkan::TextureView

*Struct*

**Methods:**

- `fn raw_handle(self: &Self) -> vk::ImageView` - # Safety

**Traits:** DynTextureView

**Trait Implementations:**

- **DynResource**
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::vulkan::Workarounds

*Struct*

Workaround flags.

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<Workarounds>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<Workarounds>` - Yield a set of contained named flags values.

**Traits:** Copy, PublicFlags, Eq

**Trait Implementations:**

- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **BitOr**
  - `fn bitor(self: Self, other: Workarounds) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> Workarounds`
  - `fn all_named() -> Workarounds`



## Module: conv



