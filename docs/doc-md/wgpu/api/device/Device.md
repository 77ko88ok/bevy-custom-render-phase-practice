**wgpu > api > device > Device**

# Module: api::device::Device

## Contents

**Functions**

- [`create_bind_group`](#create_bind_group) - Creates a new [`BindGroup`].
- [`create_bind_group_layout`](#create_bind_group_layout) - Creates a [`BindGroupLayout`].
- [`create_buffer`](#create_buffer) - Creates a [`Buffer`].
- [`create_command_encoder`](#create_command_encoder) - Creates an empty [`CommandEncoder`].
- [`create_compute_pipeline`](#create_compute_pipeline) - Creates a [`ComputePipeline`].
- [`create_external_texture`](#create_external_texture) - Creates a new [`ExternalTexture`].
- [`create_mesh_pipeline`](#create_mesh_pipeline) - Creates a mesh shader based [`RenderPipeline`].
- [`create_pipeline_cache`](#create_pipeline_cache) - Create a [`PipelineCache`] with initial data
- [`create_pipeline_layout`](#create_pipeline_layout) - Creates a [`PipelineLayout`].
- [`create_query_set`](#create_query_set) - Creates a new [`QuerySet`].
- [`create_render_bundle_encoder`](#create_render_bundle_encoder) - Creates an empty [`RenderBundleEncoder`].
- [`create_render_pipeline`](#create_render_pipeline) - Creates a [`RenderPipeline`].
- [`create_sampler`](#create_sampler) - Creates a new [`Sampler`].
- [`create_shader_module`](#create_shader_module) - Creates a shader module.
- [`create_shader_module_passthrough`](#create_shader_module_passthrough) - Creates a shader module which will bypass wgpu's shader tooling and validation and be used directly by the backend.
- [`create_shader_module_trusted`](#create_shader_module_trusted) - Creates a shader module with flags to dictate runtime checks.
- [`create_texture`](#create_texture) - Creates a new [`Texture`].
- [`on_uncaptured_error`](#on_uncaptured_error) - Set a callback which will be called for all errors that are not handled in error scopes.
- [`poll`](#poll) - Check for resource cleanups and mapping callbacks. Will block if [`PollType::Wait`] is passed.
- [`push_error_scope`](#push_error_scope) - Push an error scope on this device's thread-local error scope
- [`set_device_lost_callback`](#set_device_lost_callback) - Set a DeviceLostCallback on this device.

---

## wgpu::api::device::Device::create_bind_group

*Function*

Creates a new [`BindGroup`].

```rust
fn create_bind_group(self: &Self, desc: &BindGroupDescriptor) -> BindGroup
```



## wgpu::api::device::Device::create_bind_group_layout

*Function*

Creates a [`BindGroupLayout`].

```rust
fn create_bind_group_layout(self: &Self, desc: &BindGroupLayoutDescriptor) -> BindGroupLayout
```



## wgpu::api::device::Device::create_buffer

*Function*

Creates a [`Buffer`].

```rust
fn create_buffer(self: &Self, desc: &BufferDescriptor) -> Buffer
```



## wgpu::api::device::Device::create_command_encoder

*Function*

Creates an empty [`CommandEncoder`].

```rust
fn create_command_encoder(self: &Self, desc: &CommandEncoderDescriptor) -> CommandEncoder
```



## wgpu::api::device::Device::create_compute_pipeline

*Function*

Creates a [`ComputePipeline`].

```rust
fn create_compute_pipeline(self: &Self, desc: &ComputePipelineDescriptor) -> ComputePipeline
```



## wgpu::api::device::Device::create_external_texture

*Function*

Creates a new [`ExternalTexture`].

```rust
fn create_external_texture(self: &Self, desc: &ExternalTextureDescriptor, planes: &[&TextureView]) -> ExternalTexture
```



## wgpu::api::device::Device::create_mesh_pipeline

*Function*

Creates a mesh shader based [`RenderPipeline`].

```rust
fn create_mesh_pipeline(self: &Self, desc: &MeshPipelineDescriptor) -> RenderPipeline
```



## wgpu::api::device::Device::create_pipeline_cache

*Function*

Create a [`PipelineCache`] with initial data

This can be passed to [`Device::create_compute_pipeline`]
and [`Device::create_render_pipeline`] to either accelerate these
or add the cache results from those.

# Safety

If the `data` field of `desc` is set, it must have previously been returned from a call
to [`PipelineCache::get_data`][^saving]. This `data` will only be used if it came
from an adapter with the same [`util::pipeline_cache_key`].
This *is* compatible across wgpu versions, as any data format change will
be accounted for.

It is *not* supported to bring caches from previous direct uses of backend APIs
into this method.

# Errors

Returns an error value if:
 * the [`PIPELINE_CACHE`](wgt::Features::PIPELINE_CACHE) feature is not enabled
 * this device is invalid; or
 * the device is out of memory

This method also returns an error value if:
 * The `fallback` field on `desc` is false; and
 * the `data` provided would not be used[^data_not_used]

If an error value is used in subsequent calls, default caching will be used.

[^saving]: We do recognise that saving this data to disk means this condition
is impossible to fully prove. Consider the risks for your own application in this case.

[^data_not_used]: This data may be not used if: the data was produced by a prior
version of wgpu; or was created for an incompatible adapter, or there was a GPU driver
update. In some cases, the data might not be used and a real value is returned,
this is left to the discretion of GPU drivers.

```rust
fn create_pipeline_cache(self: &Self, desc: &PipelineCacheDescriptor) -> PipelineCache
```



## wgpu::api::device::Device::create_pipeline_layout

*Function*

Creates a [`PipelineLayout`].

```rust
fn create_pipeline_layout(self: &Self, desc: &PipelineLayoutDescriptor) -> PipelineLayout
```



## wgpu::api::device::Device::create_query_set

*Function*

Creates a new [`QuerySet`].

```rust
fn create_query_set(self: &Self, desc: &QuerySetDescriptor) -> QuerySet
```



## wgpu::api::device::Device::create_render_bundle_encoder

*Function*

Creates an empty [`RenderBundleEncoder`].

```rust
fn create_render_bundle_encoder<'a>(self: &Self, desc: &RenderBundleEncoderDescriptor) -> RenderBundleEncoder<'a>
```



## wgpu::api::device::Device::create_render_pipeline

*Function*

Creates a [`RenderPipeline`].

```rust
fn create_render_pipeline(self: &Self, desc: &RenderPipelineDescriptor) -> RenderPipeline
```



## wgpu::api::device::Device::create_sampler

*Function*

Creates a new [`Sampler`].

`desc` specifies the behavior of the sampler.

```rust
fn create_sampler(self: &Self, desc: &SamplerDescriptor) -> Sampler
```



## wgpu::api::device::Device::create_shader_module

*Function*

Creates a shader module.

<div class="warning">

This function may consume a lot of stack space. Compiler-enforced limits for parsing
recursion exist; if shader compilation runs into them, it will return an error gracefully.
However, on some build profiles and platforms, the default stack size for a thread may be
exceeded before this limit is reached during parsing. Callers should ensure that there is
enough stack space for this, particularly if calls to this method are exposed to user
input.

</div>

```rust
fn create_shader_module(self: &Self, desc: ShaderModuleDescriptor) -> ShaderModule
```



## wgpu::api::device::Device::create_shader_module_passthrough

*Function*

Creates a shader module which will bypass wgpu's shader tooling and validation and be used directly by the backend.

# Safety

This function passes data to the backend as-is and can potentially result in a
driver crash or bogus behaviour. No attempt is made to ensure that data is valid.

```rust
fn create_shader_module_passthrough(self: &Self, desc: ShaderModuleDescriptorPassthrough) -> ShaderModule
```



## wgpu::api::device::Device::create_shader_module_trusted

*Function*

Creates a shader module with flags to dictate runtime checks.

When running on WebGPU, this will merely call [`create_shader_module`][csm].

# Safety

In contrast with [`create_shader_module`][csm] this function
creates a shader module with user-customizable runtime checks which allows shaders to
perform operations which can lead to undefined behavior like indexing out of bounds,
thus it's the caller responsibility to pass a shader which doesn't perform any of this
operations.

See the documentation for [`ShaderRuntimeChecks`] for more information about specific checks.

[csm]: Self::create_shader_module

```rust
fn create_shader_module_trusted(self: &Self, desc: ShaderModuleDescriptor, runtime_checks: crate::ShaderRuntimeChecks) -> ShaderModule
```



## wgpu::api::device::Device::create_texture

*Function*

Creates a new [`Texture`].

`desc` specifies the general format of the texture.

```rust
fn create_texture(self: &Self, desc: &TextureDescriptor) -> Texture
```



## wgpu::api::device::Device::on_uncaptured_error

*Function*

Set a callback which will be called for all errors that are not handled in error scopes.

```rust
fn on_uncaptured_error(self: &Self, handler: Arc<dyn UncapturedErrorHandler>)
```



## wgpu::api::device::Device::poll

*Function*

Check for resource cleanups and mapping callbacks. Will block if [`PollType::Wait`] is passed.

Return `true` if the queue is empty, or `false` if there are more queue
submissions still in flight. (Note that, unless access to the [`Queue`] is
coordinated somehow, this information could be out of date by the time
the caller receives it. `Queue`s can be shared between threads, so
other threads could submit new work at any time.)

When running on WebGPU, this is a no-op. `Device`s are automatically polled.

```rust
fn poll(self: &Self, poll_type: PollType) -> Result<crate::PollStatus, crate::PollError>
```



## wgpu::api::device::Device::push_error_scope

*Function*

Push an error scope on this device's thread-local error scope
stack. All operations on this device, or on resources created
from this device, will have their errors captured by this scope
until the scope is popped.

Scopes must be popped in reverse order to their creation. If
a guard is dropped without being `pop()`ped, the scope will be
popped, and the captured errors will be dropped.

Multiple error scopes may be active at one time, forming a stack.
Each error will be reported to the inner-most scope that matches
its filter.

With the `std` feature enabled, this stack is **thread-local**.
Without, this is **global** to all threads.

```rust
# async move {
# let device: wgpu::Device = unreachable!();
let error_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);

// ...
// do work that may produce validation errors
// ...

// pop the error scope and get a future for the result
let error_future = error_scope.pop();

// await the future to get the error, if any
let error = error_future.await;
# };
```

```rust
fn push_error_scope(self: &Self, filter: ErrorFilter) -> ErrorScopeGuard
```



## wgpu::api::device::Device::set_device_lost_callback

*Function*

Set a DeviceLostCallback on this device.

```rust
fn set_device_lost_callback<impl Fn(DeviceLostReason, String) + Send + 'static>(self: &Self, callback: impl Trait)
```



