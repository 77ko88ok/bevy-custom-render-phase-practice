**wgpu > api > command_encoder > CommandEncoder**

# Module: api::command_encoder::CommandEncoder

## Contents

**Functions**

- [`as_hal_mut`](#as_hal_mut) - Get the [`wgpu_hal`] command encoder from this `CommandEncoder`.
- [`begin_compute_pass`](#begin_compute_pass) - Begins recording of a compute pass.
- [`begin_render_pass`](#begin_render_pass) - Begins recording of a render pass.
- [`copy_buffer_to_buffer`](#copy_buffer_to_buffer) - Copy data from one buffer to another.
- [`copy_buffer_to_texture`](#copy_buffer_to_texture) - Copy data from a buffer to a texture.
- [`copy_texture_to_buffer`](#copy_texture_to_buffer) - Copy data from a texture to a buffer.
- [`copy_texture_to_texture`](#copy_texture_to_texture) - Copy data from one texture to another.
- [`finish`](#finish) - Finishes recording and returns a [`CommandBuffer`] that can be submitted for execution.
- [`map_buffer_on_submit`](#map_buffer_on_submit) - On submission, maps the buffer to host (CPU) memory, making it available
- [`resolve_query_set`](#resolve_query_set) - Copies query results stored in `query_set` into `destination` so that they can be read
- [`transition_resources`](#transition_resources) - Transition resources to an underlying hal resource state.

---

## wgpu::api::command_encoder::CommandEncoder::as_hal_mut

*Function*

Get the [`wgpu_hal`] command encoder from this `CommandEncoder`.

The returned command encoder will be ready to record onto.

# Errors

This method will pass in [`None`] if:
- The encoder is not from the backend specified by `A`.
- The encoder is from the `webgpu` or `custom` backend.

# Types

The callback argument depends on the backend:

- [`hal::api::Vulkan`] uses [`hal::vulkan::CommandEncoder`]
- `hal::api::Metal` uses `hal::metal::CommandEncoder`
- [`hal::api::Dx12`] uses [`hal::dx12::CommandEncoder`]
- `hal::api::Gles` uses `hal::gles::CommandEncoder`

# Safety

- The raw handle obtained from the `A::CommandEncoder` must not be manually destroyed.
- You must not end the command buffer; wgpu will do it when you call finish.
- The wgpu command encoder must not be interacted with in any way while recording is
  happening to the wgpu_hal or backend command encoder.

```rust
fn as_hal_mut<A, F, R>(self: & mut Self, hal_command_encoder_callback: F) -> R
```



## wgpu::api::command_encoder::CommandEncoder::begin_compute_pass

*Function*

Begins recording of a compute pass.

This function returns a [`ComputePass`] object which records a single compute pass.

As long as the returned  [`ComputePass`] has not ended,
any mutating operation on this command encoder causes an error and invalidates it.
Note that the `'encoder` lifetime relationship protects against this,
but it is possible to opt out of it by calling [`ComputePass::forget_lifetime`].
This can be useful for runtime handling of the encoder->pass
dependency e.g. when pass and encoder are stored in the same data structure.

```rust
fn begin_compute_pass<'encoder>(self: &'encoder  mut Self, desc: &ComputePassDescriptor) -> ComputePass<'encoder>
```



## wgpu::api::command_encoder::CommandEncoder::begin_render_pass

*Function*

Begins recording of a render pass.

This function returns a [`RenderPass`] object which records a single render pass.

As long as the returned  [`RenderPass`] has not ended,
any mutating operation on this command encoder causes an error and invalidates it.
Note that the `'encoder` lifetime relationship protects against this,
but it is possible to opt out of it by calling [`RenderPass::forget_lifetime`].
This can be useful for runtime handling of the encoder->pass
dependency e.g. when pass and encoder are stored in the same data structure.

```rust
fn begin_render_pass<'encoder>(self: &'encoder  mut Self, desc: &RenderPassDescriptor) -> RenderPass<'encoder>
```



## wgpu::api::command_encoder::CommandEncoder::copy_buffer_to_buffer

*Function*

Copy data from one buffer to another.

# Panics

- Buffer offsets or copy size not a multiple of [`COPY_BUFFER_ALIGNMENT`].
- Copy would overrun buffer.
- Copy within the same buffer.

```rust
fn copy_buffer_to_buffer<impl Into<Option<BufferAddress>>>(self: & mut Self, source: &Buffer, source_offset: BufferAddress, destination: &Buffer, destination_offset: BufferAddress, copy_size: impl Trait)
```



## wgpu::api::command_encoder::CommandEncoder::copy_buffer_to_texture

*Function*

Copy data from a buffer to a texture.

```rust
fn copy_buffer_to_texture(self: & mut Self, source: TexelCopyBufferInfo, destination: TexelCopyTextureInfo, copy_size: Extent3d)
```



## wgpu::api::command_encoder::CommandEncoder::copy_texture_to_buffer

*Function*

Copy data from a texture to a buffer.

```rust
fn copy_texture_to_buffer(self: & mut Self, source: TexelCopyTextureInfo, destination: TexelCopyBufferInfo, copy_size: Extent3d)
```



## wgpu::api::command_encoder::CommandEncoder::copy_texture_to_texture

*Function*

Copy data from one texture to another.

# Panics

- Textures are not the same type
- If a depth texture, or a multisampled texture, the entire texture must be copied
- Copy would overrun either texture

```rust
fn copy_texture_to_texture(self: & mut Self, source: TexelCopyTextureInfo, destination: TexelCopyTextureInfo, copy_size: Extent3d)
```



## wgpu::api::command_encoder::CommandEncoder::finish

*Function*

Finishes recording and returns a [`CommandBuffer`] that can be submitted for execution.

```rust
fn finish(self: Self) -> CommandBuffer
```



## wgpu::api::command_encoder::CommandEncoder::map_buffer_on_submit

*Function*

On submission, maps the buffer to host (CPU) memory, making it available
for reading or writing via [`get_mapped_range()`](Buffer::get_mapped_range).
The buffer becomes accessible once the `callback` is invoked with [`Ok`].

Use this when you need to submit work that uses the buffer before mapping it.
Because that submission must happen before calling `map_async`, this method
schedules the mapping for after submission, avoiding extra calls to
[`Buffer::map_async()`] or [`BufferSlice::map_async()`] and letting you start
the mapping from a more convenient place.

For the callback to run, either [`queue.submit(..)`][q::s], [`instance.poll_all(..)`][i::p_a],
or [`device.poll(..)`][d::p] must be called elsewhere in the runtime, possibly integrated
into an event loop or run on a separate thread.

The callback runs on the thread that first calls one of the above functions
after the GPU work completes. There are no restrictions on the code you can run
in the callback; however, on native the polling call will not return until the
callback finishes, so keep callbacks short (set flags, send messages, etc.).

While a buffer is mapped, it cannot be used by other commands; at any time,
either the GPU or the CPU has exclusive access to the buffer’s contents.

# Panics

- If `bounds` is outside the bounds of `buffer`.

# Panics During Submit

- If the buffer is already mapped.
- If the buffer’s [`BufferUsages`] do not allow the requested [`MapMode`].
- If `bounds` is outside of the bounds of `buffer`.
- If `bounds` does not start at a multiple of [`MAP_ALIGNMENT`].
- If `bounds` has a length that is not a multiple of 4.

[q::s]: Queue::submit
[i::p_a]: Instance::poll_all
[d::p]: Device::poll
[CEmbos]: CommandEncoder::map_buffer_on_submit
[CBmbos]: CommandBuffer::map_buffer_on_submit
[RPmbos]: RenderPass::map_buffer_on_submit
[CPmbos]: ComputePass::map_buffer_on_submit

```rust
fn map_buffer_on_submit<S, impl FnOnce(Result<(), BufferAsyncError>) + WasmNotSend + 'static>(self: &Self, buffer: &api::Buffer, mode: MapMode, bounds: S, callback: impl Trait)
```



## wgpu::api::command_encoder::CommandEncoder::resolve_query_set

*Function*

Copies query results stored in `query_set` into `destination` so that they can be read
by compute shaders or buffer operations.

* `query_range` is the range of query result indices to copy from `query_set`.
  Occlusion and timestamp queries occupy 1 result index each;
  for pipeline statistics queries, see [`PipelineStatisticsTypes`].
* `destination_offset` is the offset within `destination` to start writing at.
  It must be a multiple of [`QUERY_RESOLVE_BUFFER_ALIGNMENT`].

The length of the data written to `destination` will be 8 bytes ([`QUERY_SIZE`])
times the number of elements in `query_range`.

For further information about using queries, see [`QuerySet`].

```rust
fn resolve_query_set(self: & mut Self, query_set: &QuerySet, query_range: Range<u32>, destination: &Buffer, destination_offset: BufferAddress)
```



## wgpu::api::command_encoder::CommandEncoder::transition_resources

*Function*

Transition resources to an underlying hal resource state.

This is an advanced, native-only API (no-op on web) that has two main use cases:

# Batching Barriers

Wgpu does not have a global view of the frame when recording command buffers. When you submit multiple command buffers in a single queue submission, wgpu may need to record and
insert new command buffers (holding 1 or more barrier commands) in between the user-supplied command buffers in order to ensure that resources are transitioned to the correct state
for the start of the next user-supplied command buffer.

Wgpu does not currently attempt to batch multiple of these generated command buffers/barriers together, which may lead to suboptimal barrier placement.

Consider the following scenario, where the user does `queue.submit(&[a, b, c])`:
* CommandBuffer A: Use resource X as a render pass attachment
* CommandBuffer B: Use resource Y as a render pass attachment
* CommandBuffer C: Use resources X and Y in a bind group

At submission time, wgpu will record and insert some new command buffers, resulting in a submission that looks like `queue.submit(&[0, a, 1, b, 2, c])`:
* CommandBuffer 0: Barrier to transition resource X from TextureUses::RESOURCE (from last frame) to TextureUses::COLOR_TARGET
* CommandBuffer A: Use resource X as a render pass attachment
* CommandBuffer 1: Barrier to transition resource Y from TextureUses::RESOURCE (from last frame) to TextureUses::COLOR_TARGET
* CommandBuffer B: Use resource Y as a render pass attachment
* CommandBuffer 2: Barrier to transition resources X and Y from TextureUses::COLOR_TARGET to TextureUses::RESOURCE
* CommandBuffer C: Use resources X and Y in a bind group

To prevent this, after profiling their app, an advanced user might choose to instead do `queue.submit(&[a, b, c])`:
* CommandBuffer A:
    * Use [`CommandEncoder::transition_resources`] to transition resources X and Y from TextureUses::RESOURCE (from last frame) to TextureUses::COLOR_TARGET
    * Use resource X as a render pass attachment
* CommandBuffer B: Use resource Y as a render pass attachment
* CommandBuffer C:
    * Use [`CommandEncoder::transition_resources`] to transition resources X and Y from TextureUses::COLOR_TARGET to TextureUses::RESOURCE
    * Use resources X and Y in a bind group

At submission time, wgpu will record and insert some new command buffers, resulting in a submission that looks like `queue.submit(&[0, a, b, 1, c])`:
* CommandBuffer 0: Barrier to transition resources X and Y from TextureUses::RESOURCE (from last frame) to TextureUses::COLOR_TARGET
* CommandBuffer A: Use resource X as a render pass attachment
* CommandBuffer B: Use resource Y as a render pass attachment
* CommandBuffer 1: Barrier to transition resources X and Y from TextureUses::COLOR_TARGET to TextureUses::RESOURCE
* CommandBuffer C: Use resources X and Y in a bind group

Which eliminates the extra command buffer and barrier between command buffers A and B.

# Native Interoperability

A user wanting to interoperate with the underlying native graphics APIs (Vulkan, DirectX12, Metal, etc) can use this API to generate barriers between wgpu commands and
the native API commands, for synchronization and resource state transition purposes.

```rust
fn transition_resources<'a, impl Iterator<Item = wgt::BufferTransition<&'a Buffer>>, impl Iterator<Item = wgt::TextureTransition<&'a Texture>>>(self: & mut Self, buffer_transitions: impl Trait, texture_transitions: impl Trait)
```



