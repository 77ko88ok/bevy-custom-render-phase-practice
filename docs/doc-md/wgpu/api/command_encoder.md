**wgpu > api > command_encoder**

# Module: api::command_encoder

## Contents

**Structs**

- [`CommandEncoder`](#commandencoder) - Encodes a series of GPU operations.

**Type Aliases**

- [`CommandEncoderDescriptor`](#commandencoderdescriptor) - Describes a [`CommandEncoder`].
- [`TexelCopyBufferInfo`](#texelcopybufferinfo) - View of a buffer which can be used to copy to/from a texture.
- [`TexelCopyTextureInfo`](#texelcopytextureinfo) - View of a texture which can be used to copy to/from a buffer/texture.

---

## wgpu::api::command_encoder::CommandEncoder

*Struct*

Encodes a series of GPU operations.

A command encoder can record [`RenderPass`]es, [`ComputePass`]es,
and transfer operations between driver-managed resources like [`Buffer`]s and [`Texture`]s.

When finished recording, call [`CommandEncoder::finish`] to obtain a [`CommandBuffer`] which may
be submitted for execution.

Corresponds to [WebGPU `GPUCommandEncoder`](https://gpuweb.github.io/gpuweb/#command-encoder).

**Methods:**

- `fn write_timestamp(self: & mut Self, query_set: &QuerySet, query_index: u32)` - Issue a timestamp command at this point in the queue.
- `fn finish(self: Self) -> CommandBuffer` - Finishes recording and returns a [`CommandBuffer`] that can be submitted for execution.
- `fn begin_render_pass<'encoder>(self: &'encoder  mut Self, desc: &RenderPassDescriptor) -> RenderPass<'encoder>` - Begins recording of a render pass.
- `fn begin_compute_pass<'encoder>(self: &'encoder  mut Self, desc: &ComputePassDescriptor) -> ComputePass<'encoder>` - Begins recording of a compute pass.
- `fn copy_buffer_to_buffer<impl Into<Option<BufferAddress>>>(self: & mut Self, source: &Buffer, source_offset: BufferAddress, destination: &Buffer, destination_offset: BufferAddress, copy_size: impl Trait)` - Copy data from one buffer to another.
- `fn copy_buffer_to_texture(self: & mut Self, source: TexelCopyBufferInfo, destination: TexelCopyTextureInfo, copy_size: Extent3d)` - Copy data from a buffer to a texture.
- `fn copy_texture_to_buffer(self: & mut Self, source: TexelCopyTextureInfo, destination: TexelCopyBufferInfo, copy_size: Extent3d)` - Copy data from a texture to a buffer.
- `fn copy_texture_to_texture(self: & mut Self, source: TexelCopyTextureInfo, destination: TexelCopyTextureInfo, copy_size: Extent3d)` - Copy data from one texture to another.
- `fn clear_texture(self: & mut Self, texture: &Texture, subresource_range: &ImageSubresourceRange)` - Clears texture to zero.
- `fn clear_buffer(self: & mut Self, buffer: &Buffer, offset: BufferAddress, size: Option<BufferAddress>)` - Clears buffer to zero.
- `fn insert_debug_marker(self: & mut Self, label: &str)` - Inserts debug marker.
- `fn push_debug_group(self: & mut Self, label: &str)` - Start record commands and group it into debug marker group.
- `fn pop_debug_group(self: & mut Self)` - Stops command recording and creates debug group.
- `fn resolve_query_set(self: & mut Self, query_set: &QuerySet, query_range: Range<u32>, destination: &Buffer, destination_offset: BufferAddress)` - Copies query results stored in `query_set` into `destination` so that they can be read
- `fn map_buffer_on_submit<S, impl FnOnce(Result<(), BufferAsyncError>) + WasmNotSend + 'static>(self: &Self, buffer: &api::Buffer, mode: MapMode, bounds: S, callback: impl Trait)` - On submission, maps the buffer to host (CPU) memory, making it available
- `fn on_submitted_work_done<impl FnOnce() + Send + 'static>(self: &Self, callback: impl Trait)` - Registers a callback that is invoked when this command buffer’s work finishes
- `fn as_hal_mut<A, F, R>(self: & mut Self, hal_command_encoder_callback: F) -> R` - Get the [`wgpu_hal`] command encoder from this `CommandEncoder`.
- `fn mark_acceleration_structures_built<'a, impl IntoIterator<Item = &'a Blas>, impl IntoIterator<Item = &'a Tlas>>(self: &Self, blas: impl Trait, tlas: impl Trait)` - When encoding the acceleration structure build with the raw Hal encoder
- `fn build_acceleration_structures<'a, impl IntoIterator<Item = &'a BlasBuildEntry<'a>>, impl IntoIterator<Item = &'a Tlas>>(self: & mut Self, blas: impl Trait, tlas: impl Trait)` - Build bottom and top level acceleration structures.
- `fn transition_resources<'a, impl Iterator<Item = wgt::BufferTransition<&'a Buffer>>, impl Iterator<Item = wgt::TextureTransition<&'a Texture>>>(self: & mut Self, buffer_transitions: impl Trait, texture_transitions: impl Trait)` - Transition resources to an underlying hal resource state.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`



## wgpu::api::command_encoder::CommandEncoderDescriptor

*Type Alias*: `wgt::CommandEncoderDescriptor<Label<'a>>`

Describes a [`CommandEncoder`].

For use with [`Device::create_command_encoder`].

Corresponds to [WebGPU `GPUCommandEncoderDescriptor`](
https://gpuweb.github.io/gpuweb/#dictdef-gpucommandencoderdescriptor).



## wgpu::api::command_encoder::TexelCopyBufferInfo

*Type Alias*: `TexelCopyBufferInfoBase<&'a Buffer>`

View of a buffer which can be used to copy to/from a texture.

Corresponds to [WebGPU `GPUTexelCopyBufferInfo`](
https://gpuweb.github.io/gpuweb/#dictdef-gpuimagecopybuffer).



## wgpu::api::command_encoder::TexelCopyTextureInfo

*Type Alias*: `TexelCopyTextureInfoBase<&'a Texture>`

View of a texture which can be used to copy to/from a buffer/texture.

Corresponds to [WebGPU `GPUTexelCopyTextureInfo`](
https://gpuweb.github.io/gpuweb/#dictdef-gpuimagecopytexture).



