**wgpu_core > device > resource**

# Module: device::resource

## Contents

**Structs**

- [`Device`](#device) - Structure describing a logical device. Some members are internally mutable,
- [`ExternalTextureParams`](#externaltextureparams) - Parameters provided to shaders via a uniform buffer of the type

---

## wgpu_core::device::resource::Device

*Struct*

Structure describing a logical device. Some members are internally mutable,
stored behind mutexes.

**Methods:**

- `fn create_blas(self: &Arc<Self>, blas_desc: &resource::BlasDescriptor, sizes: wgt::BlasGeometrySizeDescriptors) -> Result<Arc<resource::Blas>, CreateBlasError>`
- `fn create_tlas(self: &Arc<Self>, desc: &resource::TlasDescriptor) -> Result<Arc<resource::Tlas>, CreateTlasError>`
- `fn start_graphics_debugger_capture(self: &Self)` - # Safety
- `fn stop_graphics_debugger_capture(self: &Self)` - # Safety
- `fn late_init_resources_with_queue(self: &Arc<Self>) -> Result<(), RequestDeviceError>`
- `fn backend(self: &Self) -> wgt::Backend` - Returns the backend this device is using.
- `fn is_valid(self: &Self) -> bool`
- `fn check_is_valid(self: &Self) -> Result<(), DeviceError>`
- `fn lose_if_oom(self: &Self)` - Checks that we are operating within the memory budget reported by the native APIs.
- `fn handle_hal_error(self: &Self, error: hal::DeviceError) -> DeviceError`
- `fn handle_hal_error_with_nonfatal_oom(self: &Self, error: hal::DeviceError) -> DeviceError`
- `fn get_queue(self: &Self) -> Option<Arc<Queue>>`
- `fn set_queue(self: &Self, queue: &Arc<Queue>)`
- `fn poll(self: &Self, poll_type: wgt::PollType<crate::SubmissionIndex>) -> Result<wgt::PollStatus, WaitIdleError>`
- `fn create_buffer(self: &Arc<Self>, desc: &resource::BufferDescriptor) -> Result<Arc<Buffer>, resource::CreateBufferError>`
- `fn create_texture(self: &Arc<Self>, desc: &resource::TextureDescriptor) -> (Arc<Texture>, Option<resource::CreateTextureError>)`
- `fn create_texture_error(self: &Arc<Self>, desc: &resource::TextureDescriptor) -> Arc<Texture>` - Creates a texture that is guaranteed to be invalid
- `fn create_texture_view(self: &Arc<Self>, texture: &Arc<Texture>, desc: &resource::TextureViewDescriptor) -> Result<Arc<TextureView>, resource::CreateTextureViewError>`
- `fn create_external_texture(self: &Arc<Self>, desc: &resource::ExternalTextureDescriptor, planes: &[Arc<TextureView>]) -> Result<Arc<ExternalTexture>, resource::CreateExternalTextureError>`
- `fn create_sampler(self: &Arc<Self>, desc: &resource::SamplerDescriptor) -> Result<Arc<Sampler>, resource::CreateSamplerError>`
- `fn create_shader_module<'a>(self: &Arc<Self>, desc: &pipeline::ShaderModuleDescriptor<'a>, source: pipeline::ShaderModuleSource<'a>) -> Result<Arc<pipeline::ShaderModule>, pipeline::CreateShaderModuleError>`
- `fn create_bind_group_layout(self: &Arc<Self>, desc: &binding_model::BindGroupLayoutDescriptor) -> (Arc<BindGroupLayout>, Option<CreateBindGroupLayoutError>)`
- `fn create_bind_group(self: &Arc<Self>, desc: binding_model::ResolvedBindGroupDescriptor) -> Result<Arc<BindGroup>, CreateBindGroupError>`
- `fn create_pipeline_layout(self: &Arc<Self>, desc: &binding_model::ResolvedPipelineLayoutDescriptor) -> (Arc<binding_model::PipelineLayout>, Option<binding_model::CreatePipelineLayoutError>)`
- `fn create_compute_pipeline(self: &Arc<Self>, desc: pipeline::ResolvedComputePipelineDescriptor) -> (Arc<pipeline::ComputePipeline>, Option<pipeline::CreateComputePipelineError>)`
- `fn create_compute_pipeline_inner(self: &Arc<Self>, desc: pipeline::ResolvedComputePipelineDescriptor) -> Result<Arc<pipeline::ComputePipeline>, pipeline::CreateComputePipelineError>`
- `fn create_render_pipeline(self: &Arc<Self>, desc: pipeline::ResolvedGeneralRenderPipelineDescriptor) -> (Arc<pipeline::RenderPipeline>, Option<pipeline::CreateRenderPipelineError>)`
- `fn create_render_pipeline_inner(self: &Arc<Self>, desc: pipeline::ResolvedGeneralRenderPipelineDescriptor) -> Result<Arc<pipeline::RenderPipeline>, pipeline::CreateRenderPipelineError>`
- `fn create_pipeline_cache(self: &Arc<Self>, desc: &pipeline::PipelineCacheDescriptor) -> Result<Arc<pipeline::PipelineCache>, pipeline::CreatePipelineCacheError>` - # Safety
- `fn create_query_set(self: &Arc<Self>, desc: &resource::QuerySetDescriptor) -> Result<Arc<QuerySet>, resource::CreateQuerySetError>`
- `fn configure_surface(self: &Arc<Self>, surface: &crate::instance::Surface, config: &wgt::SurfaceConfiguration<Vec<TextureFormat>>) -> Option<present::ConfigureSurfaceError>`
- `fn get_hal_counters(self: &Self) -> wgt::HalCounters`
- `fn generate_allocator_report(self: &Self) -> Option<wgt::AllocatorReport>`

**Traits:** ResourceType

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Labeled**
  - `fn label(self: &Self) -> &str`
- **Drop**
  - `fn drop(self: & mut Self)`



## wgpu_core::device::resource::ExternalTextureParams

*Struct*

Parameters provided to shaders via a uniform buffer of the type
[`NagaExternalTextureParams`], describing an [`ExternalTexture`] resource
binding.

[`NagaExternalTextureParams`]: naga::SpecialTypes::external_texture_params
[`ExternalTexture`]: binding_model::BindingResource::ExternalTexture

**Fields:**
- `yuv_conversion_matrix: [f32; 16]` - 4x4 column-major matrix with which to convert sampled YCbCr values
- `gamut_conversion_matrix: [f32; 12]` - 3x3 column-major matrix to transform linear RGB values in the source
- `src_transfer_function: wgt::ExternalTextureTransferFunction` - Transfer function for the source color space. The *inverse* of this
- `dst_transfer_function: wgt::ExternalTextureTransferFunction` - Transfer function for the destination color space. This will be applied
- `sample_transform: [f32; 6]` - Transform to apply to [`ImageSample`] coordinates.
- `load_transform: [f32; 6]` - Transform to apply to [`ImageLoad`] coordinates.
- `size: [u32; 2]` - Size of the external texture.
- `num_planes: u32` - Number of planes. 1 indicates a single RGBA plane. 2 indicates a Y
- `_padding: [u8; 4]`

**Methods:**

- `fn from_desc<L>(desc: &wgt::ExternalTextureDescriptor<L>) -> Self`

**Traits:** Pod, Copy, Zeroable

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



