**wgpu_core > global > Global**

# Module: global::Global

## Contents

**Functions**

- [`command_encoder_transition_resources`](#command_encoder_transition_resources)
- [`create_buffer_error`](#create_buffer_error) - Assign `id_in` an error with the given `label`.
- [`device_create_bind_group`](#device_create_bind_group)
- [`device_create_buffer`](#device_create_buffer)
- [`pipeline_cache_get_data`](#pipeline_cache_get_data)
- [`queue_create_staging_buffer`](#queue_create_staging_buffer)
- [`queue_write_staging_buffer`](#queue_write_staging_buffer)
- [`queue_write_texture`](#queue_write_texture)

---

## wgpu_core::global::Global::command_encoder_transition_resources

*Function*

```rust
fn command_encoder_transition_resources<impl Iterator<Item = wgt::BufferTransition<BufferId>>, impl Iterator<Item = wgt::TextureTransition<TextureId>>>(self: &Self, command_encoder_id: CommandEncoderId, buffer_transitions: impl Trait, texture_transitions: impl Trait) -> Result<(), EncoderStateError>
```



## wgpu_core::global::Global::create_buffer_error

*Function*

Assign `id_in` an error with the given `label`.

Ensure that future attempts to use `id_in` as a buffer ID will propagate
the error, following the WebGPU ["contagious invalidity"] style.

Firefox uses this function to comply strictly with the WebGPU spec,
which requires [`GPUBufferDescriptor`] validation to be generated on the
Device timeline and leave the newly created [`GPUBuffer`] invalid.

Ideally, we would simply let [`device_create_buffer`] take care of all
of this, but some errors must be detected before we can even construct a
[`wgpu_types::BufferDescriptor`] to give it. For example, the WebGPU API
allows a `GPUBufferDescriptor`'s [`usage`] property to be any WebIDL
`unsigned long` value, but we can't construct a
[`wgpu_types::BufferUsages`] value from values with unassigned bits
set. This means we must validate `usage` before we can call
`device_create_buffer`.

When that validation fails, we must arrange for the buffer id to be
considered invalid. This method provides the means to do so.

["contagious invalidity"]: https://www.w3.org/TR/webgpu/#invalidity
[`GPUBufferDescriptor`]: https://www.w3.org/TR/webgpu/#dictdef-gpubufferdescriptor
[`GPUBuffer`]: https://www.w3.org/TR/webgpu/#gpubuffer
[`wgpu_types::BufferDescriptor`]: wgt::BufferDescriptor
[`device_create_buffer`]: Global::device_create_buffer
[`usage`]: https://www.w3.org/TR/webgpu/#dom-gputexturedescriptor-usage
[`wgpu_types::BufferUsages`]: wgt::BufferUsages

```rust
fn create_buffer_error(self: &Self, id_in: Option<id::BufferId>, desc: &resource::BufferDescriptor)
```



## wgpu_core::global::Global::device_create_bind_group

*Function*

```rust
fn device_create_bind_group(self: &Self, device_id: DeviceId, desc: &binding_model::BindGroupDescriptor, id_in: Option<id::BindGroupId>) -> (id::BindGroupId, Option<binding_model::CreateBindGroupError>)
```



## wgpu_core::global::Global::device_create_buffer

*Function*

```rust
fn device_create_buffer(self: &Self, device_id: DeviceId, desc: &resource::BufferDescriptor, id_in: Option<id::BufferId>) -> (id::BufferId, Option<CreateBufferError>)
```



## wgpu_core::global::Global::pipeline_cache_get_data

*Function*

```rust
fn pipeline_cache_get_data(self: &Self, id: id::PipelineCacheId) -> Option<Vec<u8>>
```



## wgpu_core::global::Global::queue_create_staging_buffer

*Function*

```rust
fn queue_create_staging_buffer(self: &Self, queue_id: QueueId, buffer_size: wgt::BufferSize, id_in: Option<id::StagingBufferId>) -> Result<(id::StagingBufferId, NonNull<u8>), QueueWriteError>
```



## wgpu_core::global::Global::queue_write_staging_buffer

*Function*

```rust
fn queue_write_staging_buffer(self: &Self, queue_id: QueueId, buffer_id: id::BufferId, buffer_offset: wgt::BufferAddress, staging_buffer_id: id::StagingBufferId) -> Result<(), QueueWriteError>
```



## wgpu_core::global::Global::queue_write_texture

*Function*

```rust
fn queue_write_texture(self: &Self, queue_id: QueueId, destination: &wgt::TexelCopyTextureInfo<id::TextureId>, data: &[u8], data_layout: &wgt::TexelCopyBufferLayout, size: &wgt::Extent3d) -> Result<(), QueueWriteError>
```



