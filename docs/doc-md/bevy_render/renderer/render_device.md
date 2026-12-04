**bevy_render > renderer > render_device**

# Module: renderer::render_device

## Contents

**Structs**

- [`RenderDevice`](#renderdevice) - This GPU device is responsible for the creation of most rendering and compute resources.

---

## bevy_render::renderer::render_device::RenderDevice

*Struct*

This GPU device is responsible for the creation of most rendering and compute resources.

**Methods:**

- `fn new(device: wgpu::Device) -> Self`
- `fn features(self: &Self) -> wgpu::Features` - List all [`Features`](wgpu::Features) that may be used with this device.
- `fn limits(self: &Self) -> wgpu::Limits` - List all [`Limits`](wgpu::Limits) that were requested of this device.
- `fn create_shader_module(self: &Self, desc: wgpu::ShaderModuleDescriptor) -> wgpu::ShaderModule` - Creates a [`ShaderModule`](wgpu::ShaderModule) from either SPIR-V or WGSL source code.
- `fn create_and_validate_shader_module(self: &Self, desc: wgpu::ShaderModuleDescriptor) -> wgpu::ShaderModule` - Creates and validates a [`ShaderModule`](wgpu::ShaderModule) from either SPIR-V or WGSL source code.
- `fn poll(self: &Self, maintain: wgpu::PollType) -> Result<PollStatus, PollError>` - Check for resource cleanups and mapping callbacks.
- `fn create_command_encoder(self: &Self, desc: &wgpu::CommandEncoderDescriptor) -> wgpu::CommandEncoder` - Creates an empty [`CommandEncoder`](wgpu::CommandEncoder).
- `fn create_render_bundle_encoder(self: &Self, desc: &wgpu::RenderBundleEncoderDescriptor) -> wgpu::RenderBundleEncoder` - Creates an empty [`RenderBundleEncoder`](wgpu::RenderBundleEncoder).
- `fn create_bind_group<'a, impl Into<wgpu::Label<'a>>>(self: &Self, label: impl Trait, layout: &'a BindGroupLayout, entries: &'a [BindGroupEntry<'a>]) -> BindGroup` - Creates a new [`BindGroup`](wgpu::BindGroup).
- `fn create_bind_group_layout<'a, impl Into<wgpu::Label<'a>>>(self: &Self, label: impl Trait, entries: &'a [BindGroupLayoutEntry]) -> BindGroupLayout` - Creates a [`BindGroupLayout`](wgpu::BindGroupLayout).
- `fn create_pipeline_layout(self: &Self, desc: &wgpu::PipelineLayoutDescriptor) -> wgpu::PipelineLayout` - Creates a [`PipelineLayout`](wgpu::PipelineLayout).
- `fn create_render_pipeline(self: &Self, desc: &RawRenderPipelineDescriptor) -> RenderPipeline` - Creates a [`RenderPipeline`].
- `fn create_compute_pipeline(self: &Self, desc: &wgpu::ComputePipelineDescriptor) -> ComputePipeline` - Creates a [`ComputePipeline`].
- `fn create_mesh_pipeline(self: &Self, desc: &RawMeshPipelineDescriptor) -> RenderPipeline` - Creates a [`RenderPipeline`] from a [`RawMeshPipelineDescriptor`].
- `fn create_buffer(self: &Self, desc: &wgpu::BufferDescriptor) -> Buffer` - Creates a [`Buffer`].
- `fn create_buffer_with_data(self: &Self, desc: &wgpu::util::BufferInitDescriptor) -> Buffer` - Creates a [`Buffer`] and initializes it with the specified data.
- `fn create_texture_with_data(self: &Self, render_queue: &RenderQueue, desc: &wgpu::TextureDescriptor, order: wgpu::util::TextureDataOrder, data: &[u8]) -> Texture` - Creates a new [`Texture`] and initializes it with the specified data.
- `fn create_texture(self: &Self, desc: &wgpu::TextureDescriptor) -> Texture` - Creates a new [`Texture`].
- `fn create_sampler(self: &Self, desc: &wgpu::SamplerDescriptor) -> Sampler` - Creates a new [`Sampler`].
- `fn configure_surface(self: &Self, surface: &wgpu::Surface, config: &wgpu::SurfaceConfiguration)` - Initializes [`Surface`](wgpu::Surface) for presentation.
- `fn wgpu_device(self: &Self) -> &wgpu::Device` - Returns the wgpu [`Device`](wgpu::Device).
- `fn map_buffer<impl FnOnce(Result<(), BufferAsyncError>) + Send + 'static>(self: &Self, buffer: &wgpu::BufferSlice, map_mode: wgpu::MapMode, callback: impl Trait)`
- `fn align_copy_bytes_per_row(row_bytes: usize) -> usize`
- `fn get_supported_read_only_binding_type(self: &Self, buffers_per_shader_stage: u32) -> BufferBindingType`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(device: wgpu::Device) -> Self`



