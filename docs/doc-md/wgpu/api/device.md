**wgpu > api > device**

# Module: api::device

## Contents

**Structs**

- [`Device`](#device) - Open connection to a graphics and/or compute device.
- [`ErrorScopeGuard`](#errorscopeguard) - Guard for an error scope pushed with [`Device::push_error_scope()`].
- [`RequestDeviceError`](#requestdeviceerror) - Requesting a device from an [`Adapter`] failed.

**Enums**

- [`Error`](#error) - Errors resulting from usage of GPU APIs.
- [`ErrorFilter`](#errorfilter) - Kinds of [`Error`]s a [`Device::push_error_scope()`] may be configured to catch.

**Traits**

- [`UncapturedErrorHandler`](#uncapturederrorhandler) - The callback of [`Device::on_uncaptured_error()`].

**Type Aliases**

- [`DeviceDescriptor`](#devicedescriptor) - Describes a [`Device`].
- [`ErrorSource`](#errorsource) - Lower level source of the error.

---

## wgpu::api::device::Device

*Struct*

Open connection to a graphics and/or compute device.

Responsible for the creation of most rendering and compute resources.
These are then used in commands, which are submitted to a [`Queue`].

A device may be requested from an adapter with [`Adapter::request_device`].

Corresponds to [WebGPU `GPUDevice`](https://gpuweb.github.io/gpuweb/#gpu-device).

**Methods:**

- `fn create_blas(self: &Self, desc: &CreateBlasDescriptor, sizes: BlasGeometrySizeDescriptors) -> Blas` - Create a bottom level acceleration structure, used inside a top level acceleration structure for ray tracing.
- `fn create_tlas(self: &Self, desc: &CreateTlasDescriptor) -> Tlas` - Create a top level acceleration structure, used for ray tracing.
- `fn poll(self: &Self, poll_type: PollType) -> Result<crate::PollStatus, crate::PollError>` - Check for resource cleanups and mapping callbacks. Will block if [`PollType::Wait`] is passed.
- `fn features(self: &Self) -> Features` - The [features][Features] which can be used on this device.
- `fn limits(self: &Self) -> Limits` - The limits which can be used on this device.
- `fn adapter_info(self: &Self) -> AdapterInfo` - Get info about the adapter that this device was created from.
- `fn create_shader_module(self: &Self, desc: ShaderModuleDescriptor) -> ShaderModule` - Creates a shader module.
- `fn create_shader_module_unchecked(self: &Self, desc: ShaderModuleDescriptor) -> ShaderModule` - Deprecated: Use [`create_shader_module_trusted`][csmt] instead.
- `fn create_shader_module_trusted(self: &Self, desc: ShaderModuleDescriptor, runtime_checks: crate::ShaderRuntimeChecks) -> ShaderModule` - Creates a shader module with flags to dictate runtime checks.
- `fn create_shader_module_passthrough(self: &Self, desc: ShaderModuleDescriptorPassthrough) -> ShaderModule` - Creates a shader module which will bypass wgpu's shader tooling and validation and be used directly by the backend.
- `fn create_command_encoder(self: &Self, desc: &CommandEncoderDescriptor) -> CommandEncoder` - Creates an empty [`CommandEncoder`].
- `fn create_render_bundle_encoder<'a>(self: &Self, desc: &RenderBundleEncoderDescriptor) -> RenderBundleEncoder<'a>` - Creates an empty [`RenderBundleEncoder`].
- `fn create_bind_group(self: &Self, desc: &BindGroupDescriptor) -> BindGroup` - Creates a new [`BindGroup`].
- `fn create_bind_group_layout(self: &Self, desc: &BindGroupLayoutDescriptor) -> BindGroupLayout` - Creates a [`BindGroupLayout`].
- `fn create_pipeline_layout(self: &Self, desc: &PipelineLayoutDescriptor) -> PipelineLayout` - Creates a [`PipelineLayout`].
- `fn create_render_pipeline(self: &Self, desc: &RenderPipelineDescriptor) -> RenderPipeline` - Creates a [`RenderPipeline`].
- `fn create_mesh_pipeline(self: &Self, desc: &MeshPipelineDescriptor) -> RenderPipeline` - Creates a mesh shader based [`RenderPipeline`].
- `fn create_compute_pipeline(self: &Self, desc: &ComputePipelineDescriptor) -> ComputePipeline` - Creates a [`ComputePipeline`].
- `fn create_buffer(self: &Self, desc: &BufferDescriptor) -> Buffer` - Creates a [`Buffer`].
- `fn create_texture(self: &Self, desc: &TextureDescriptor) -> Texture` - Creates a new [`Texture`].
- `fn create_texture_from_hal<A>(self: &Self, hal_texture: <A as >::Texture, desc: &TextureDescriptor, initial_state: wgt::TextureUses) -> Texture` - Creates a [`Texture`] from a wgpu-hal Texture.
- `fn create_external_texture(self: &Self, desc: &ExternalTextureDescriptor, planes: &[&TextureView]) -> ExternalTexture` - Creates a new [`ExternalTexture`].
- `fn create_buffer_from_hal<A>(self: &Self, hal_buffer: <A as >::Buffer, desc: &BufferDescriptor) -> Buffer` - Creates a [`Buffer`] from a wgpu-hal Buffer.
- `fn create_sampler(self: &Self, desc: &SamplerDescriptor) -> Sampler` - Creates a new [`Sampler`].
- `fn create_query_set(self: &Self, desc: &QuerySetDescriptor) -> QuerySet` - Creates a new [`QuerySet`].
- `fn on_uncaptured_error(self: &Self, handler: Arc<dyn UncapturedErrorHandler>)` - Set a callback which will be called for all errors that are not handled in error scopes.
- `fn push_error_scope(self: &Self, filter: ErrorFilter) -> ErrorScopeGuard` - Push an error scope on this device's thread-local error scope
- `fn start_graphics_debugger_capture(self: &Self)` - Starts a capture in the attached graphics debugger.
- `fn stop_graphics_debugger_capture(self: &Self)` - Stops the current capture in the attached graphics debugger.
- `fn get_internal_counters(self: &Self) -> wgt::InternalCounters` - Query internal counters from the native backend for debugging purposes.
- `fn generate_allocator_report(self: &Self) -> Option<wgt::AllocatorReport>` - Generate an GPU memory allocation report if the underlying backend supports it.
- `fn as_hal<A>(self: &Self) -> Option<impl Trait>` - Get the [`wgpu_hal`] device from this `Device`.
- `fn destroy(self: &Self)` - Destroy this device.
- `fn set_device_lost_callback<impl Fn(DeviceLostReason, String) + Send + 'static>(self: &Self, callback: impl Trait)` - Set a DeviceLostCallback on this device.
- `fn create_pipeline_cache(self: &Self, desc: &PipelineCacheDescriptor) -> PipelineCache` - Create a [`PipelineCache`] with initial data

**Traits:** Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **DeviceExt**
  - `fn create_buffer_init(self: &Self, descriptor: &BufferInitDescriptor) -> crate::Buffer`
  - `fn create_texture_with_data(self: &Self, queue: &crate::Queue, desc: &crate::TextureDescriptor, order: TextureDataOrder, data: &[u8]) -> crate::Texture`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu::api::device::DeviceDescriptor

*Type Alias*: `wgt::DeviceDescriptor<Label<'a>>`

Describes a [`Device`].

For use with [`Adapter::request_device`].

Corresponds to [WebGPU `GPUDeviceDescriptor`](
https://gpuweb.github.io/gpuweb/#dictdef-gpudevicedescriptor).



## wgpu::api::device::Error

*Enum*

Errors resulting from usage of GPU APIs.

By default, errors translate into panics. Depending on the backend and circumstances,
errors may occur synchronously or asynchronously. When errors need to be handled, use
[`Device::push_error_scope()`] or [`Device::on_uncaptured_error()`].

**Variants:**
- `OutOfMemory{ source: ErrorSource }` - Out of memory.
- `Validation{ source: ErrorSource, description: alloc::string::String }` - Validation error, signifying a bug in code or data provided to `wgpu`.
- `Internal{ source: ErrorSource, description: alloc::string::String }` - Internal error. Used for signalling any failures not explicitly expected by WebGPU.

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> Option<&dyn error::Error>`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu::api::device::ErrorFilter

*Enum*

Kinds of [`Error`]s a [`Device::push_error_scope()`] may be configured to catch.

**Variants:**
- `OutOfMemory` - Catch only out-of-memory errors.
- `Validation` - Catch only validation errors.
- `Internal` - Catch only internal errors.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## wgpu::api::device::ErrorScopeGuard

*Struct*

Guard for an error scope pushed with [`Device::push_error_scope()`].

Call [`pop()`] to pop the scope and get a future for the result. If
the guard is dropped without being popped explicitly, the scope will still be popped,
and the captured errors will be dropped.

This guard is neither `Send` nor `Sync`, as error scopes are handled
on a per-thread basis when the `std` feature is enabled.

[`pop()`]: ErrorScopeGuard::pop

**Methods:**

- `fn pop(self: Self) -> impl Trait` - Pops the error scope.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Drop**
  - `fn drop(self: & mut Self)`



## wgpu::api::device::ErrorSource

*Type Alias*: `alloc::boxed::Box<dyn error::Error>`

Lower level source of the error.

`Send + Sync` varies depending on configuration.



## wgpu::api::device::RequestDeviceError

*Struct*

Requesting a device from an [`Adapter`] failed.

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, _f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Error**
  - `fn source(self: &Self) -> Option<&dyn error::Error>`
- **From**
  - `fn from(error: wgc::instance::RequestDeviceError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu::api::device::UncapturedErrorHandler

*Trait*

The callback of [`Device::on_uncaptured_error()`].

It must be a function with this signature.



