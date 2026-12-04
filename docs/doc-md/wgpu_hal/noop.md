**wgpu_hal > noop**

# Module: noop

## Contents

**Structs**

- [`Api`](#api)
- [`Context`](#context)
- [`Encoder`](#encoder)
- [`Fence`](#fence)
- [`Resource`](#resource)

**Functions**

- [`adapter_info`](#adapter_info) - Returns the adapter info for the noop backend.

**Constants**

- [`CAPABILITIES`](#capabilities) - The capabilities of the noop backend.

---

## wgpu_hal::noop::Api

*Struct*

**Unit Struct**

**Traits:** Api

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::noop::CAPABILITIES

*Constant*: `crate::Capabilities`

The capabilities of the noop backend.

This is used in the test harness to construct capabilities
of the noop backend without actually initializing wgpu.



## wgpu_hal::noop::Context

*Struct*

**Trait Implementations:**

- **Queue**
  - `fn submit(self: &Self, command_buffers: &[&CommandBuffer], surface_textures: &[&Resource], (fence, fence_value): (&Fence, crate::FenceValue)) -> Result<(), crate::DeviceError>`
  - `fn present(self: &Self, surface: &Context, texture: Resource) -> Result<(), crate::SurfaceError>`
  - `fn get_timestamp_period(self: &Self) -> f32`
  - `fn wait_for_idle(self: &Self) -> Result<(), crate::DeviceError>`
- **Instance**
  - `fn init(desc: &crate::InstanceDescriptor) -> Result<Self, crate::InstanceError>`
  - `fn create_surface(self: &Self, _display_handle: raw_window_handle::RawDisplayHandle, _window_handle: raw_window_handle::RawWindowHandle) -> Result<Context, crate::InstanceError>`
  - `fn enumerate_adapters(self: &Self, _surface_hint: Option<&Context>) -> Vec<crate::ExposedAdapter<Api>>`
- **Surface**
  - `fn configure(self: &Self, device: &Context, config: &crate::SurfaceConfiguration) -> Result<(), crate::SurfaceError>`
  - `fn unconfigure(self: &Self, device: &Context)`
  - `fn acquire_texture(self: &Self, _timeout: Option<Duration>, _fence: &Fence) -> Result<crate::AcquiredSurfaceTexture<Api>, crate::SurfaceError>`
  - `fn discard_texture(self: &Self, texture: Resource)`
- **Device**
  - `fn create_buffer(self: &Self, desc: &crate::BufferDescriptor) -> Result<Buffer, crate::DeviceError>`
  - `fn destroy_buffer(self: &Self, buffer: Buffer)`
  - `fn add_raw_buffer(self: &Self, _buffer: &Buffer)`
  - `fn map_buffer(self: &Self, buffer: &Buffer, range: crate::MemoryRange) -> Result<crate::BufferMapping, crate::DeviceError>`
  - `fn unmap_buffer(self: &Self, buffer: &Buffer)`
  - `fn flush_mapped_ranges<I>(self: &Self, buffer: &Buffer, ranges: I)`
  - `fn invalidate_mapped_ranges<I>(self: &Self, buffer: &Buffer, ranges: I)`
  - `fn create_texture(self: &Self, desc: &crate::TextureDescriptor) -> Result<Resource, crate::DeviceError>`
  - `fn destroy_texture(self: &Self, texture: Resource)`
  - `fn add_raw_texture(self: &Self, _texture: &Resource)`
  - `fn create_texture_view(self: &Self, texture: &Resource, desc: &crate::TextureViewDescriptor) -> Result<Resource, crate::DeviceError>`
  - `fn destroy_texture_view(self: &Self, view: Resource)`
  - `fn create_sampler(self: &Self, desc: &crate::SamplerDescriptor) -> Result<Resource, crate::DeviceError>`
  - `fn destroy_sampler(self: &Self, sampler: Resource)`
  - `fn create_command_encoder(self: &Self, desc: &crate::CommandEncoderDescriptor<Context>) -> Result<CommandBuffer, crate::DeviceError>`
  - `fn create_bind_group_layout(self: &Self, desc: &crate::BindGroupLayoutDescriptor) -> Result<Resource, crate::DeviceError>`
  - `fn destroy_bind_group_layout(self: &Self, bg_layout: Resource)`
  - `fn create_pipeline_layout(self: &Self, desc: &crate::PipelineLayoutDescriptor<Resource>) -> Result<Resource, crate::DeviceError>`
  - `fn destroy_pipeline_layout(self: &Self, pipeline_layout: Resource)`
  - `fn create_bind_group(self: &Self, desc: &crate::BindGroupDescriptor<Resource, Buffer, Resource, Resource, Resource>) -> Result<Resource, crate::DeviceError>`
  - `fn destroy_bind_group(self: &Self, group: Resource)`
  - `fn create_shader_module(self: &Self, desc: &crate::ShaderModuleDescriptor, shader: crate::ShaderInput) -> Result<Resource, crate::ShaderError>`
  - `fn destroy_shader_module(self: &Self, module: Resource)`
  - `fn create_render_pipeline(self: &Self, desc: &crate::RenderPipelineDescriptor<Resource, Resource, Resource>) -> Result<Resource, crate::PipelineError>`
  - `fn destroy_render_pipeline(self: &Self, pipeline: Resource)`
  - `fn create_compute_pipeline(self: &Self, desc: &crate::ComputePipelineDescriptor<Resource, Resource, Resource>) -> Result<Resource, crate::PipelineError>`
  - `fn destroy_compute_pipeline(self: &Self, pipeline: Resource)`
  - `fn create_ray_tracing_pipeline(self: &Self, desc: &crate::RayTracingPipelineDescriptor<Resource, Resource, Resource>) -> Result<Resource, crate::PipelineError>`
  - `fn destroy_ray_tracing_pipeline(self: &Self, pipeline: Resource)`
  - `fn get_raytracing_pipeline_group_data(self: &Self, pipeline: &Resource, groups: core::ops::Range<u32>) -> Result<Vec<u8>, crate::DeviceError>`
  - `fn create_pipeline_cache(self: &Self, desc: &crate::PipelineCacheDescriptor) -> Result<Resource, crate::PipelineCacheError>`
  - `fn destroy_pipeline_cache(self: &Self, cache: Resource)`
  - `fn create_query_set(self: &Self, desc: &wgt::QuerySetDescriptor<crate::Label>) -> Result<Resource, crate::DeviceError>`
  - `fn destroy_query_set(self: &Self, set: Resource)`
  - `fn create_fence(self: &Self) -> Result<Fence, crate::DeviceError>`
  - `fn destroy_fence(self: &Self, fence: Fence)`
  - `fn get_fence_value(self: &Self, fence: &Fence) -> Result<crate::FenceValue, crate::DeviceError>`
  - `fn wait(self: &Self, fence: &Fence, value: crate::FenceValue, timeout: Option<Duration>) -> Result<bool, crate::DeviceError>`
  - `fn start_graphics_debugger_capture(self: &Self) -> bool`
  - `fn stop_graphics_debugger_capture(self: &Self)`
  - `fn create_acceleration_structure(self: &Self, desc: &crate::AccelerationStructureDescriptor) -> Result<Resource, crate::DeviceError>`
  - `fn get_acceleration_structure_build_sizes<'a>(self: &Self, _desc: &crate::GetAccelerationStructureBuildSizesDescriptor<'a, Buffer>) -> crate::AccelerationStructureBuildSizes`
  - `fn get_acceleration_structure_device_address(self: &Self, _acceleration_structure: &Resource) -> wgt::BufferAddress`
  - `fn destroy_acceleration_structure(self: &Self, _acceleration_structure: Resource)`
  - `fn tlas_instance_to_bytes(self: &Self, instance: TlasInstance) -> Vec<u8>`
  - `fn get_internal_counters(self: &Self) -> wgt::HalCounters`
  - `fn check_if_oom(self: &Self) -> Result<(), crate::DeviceError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **DynResource**
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
- **Adapter**
  - `fn open(self: &Self, features: wgt::Features, _limits: &wgt::Limits, _memory_hints: &wgt::MemoryHints) -> Result<crate::OpenDevice<Api>, crate::DeviceError>`
  - `fn texture_format_capabilities(self: &Self, format: wgt::TextureFormat) -> crate::TextureFormatCapabilities`
  - `fn surface_capabilities(self: &Self, surface: &Context) -> Option<crate::SurfaceCapabilities>`
  - `fn get_presentation_timestamp(self: &Self) -> wgt::PresentationTimestamp`
  - `fn get_ordered_buffer_usages(self: &Self) -> wgt::BufferUses`
  - `fn get_ordered_texture_usages(self: &Self) -> wgt::TextureUses`



## wgpu_hal::noop::Encoder

*Struct*

**Unit Struct**

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::noop::Fence

*Struct*

**Traits:** DynFence

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **DynResource**
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`



## wgpu_hal::noop::Resource

*Struct*

**Unit Struct**

**Traits:** DynQuerySet, DynSampler, DynTexture, DynBindGroupLayout, DynPipelineLayout, DynRayTracingPipeline, DynSurfaceTexture, DynBindGroup, DynPipelineCache, DynRenderPipeline, DynShaderModule, DynTextureView, DynAccelerationStructure, DynComputePipeline

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Borrow**
  - `fn borrow(self: &Self) -> &dyn crate::DynTexture`
- **DynResource**
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`



## wgpu_hal::noop::adapter_info

*Function*

Returns the adapter info for the noop backend.

This is used in the test harness to construct info about
the noop backend adapter without actually initializing wgpu.

```rust
fn adapter_info() -> wgt::AdapterInfo
```



