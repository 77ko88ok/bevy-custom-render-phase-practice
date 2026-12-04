**wgpu > api > queue**

# Module: api::queue

## Contents

**Structs**

- [`Queue`](#queue) - Handle to a command queue on a device.
- [`QueueWriteBufferView`](#queuewritebufferview) - A write-only view into a staging buffer.
- [`SubmissionIndex`](#submissionindex) - Identifier for a particular call to [`Queue::submit`]. Can be used

**Type Aliases**

- [`PollType`](#polltype) - Passed to [`Device::poll`] to control how and if it should block.

---

## wgpu::api::queue::PollType

*Type Alias*: `wgt::PollType<SubmissionIndex>`

Passed to [`Device::poll`] to control how and if it should block.



## wgpu::api::queue::Queue

*Struct*

Handle to a command queue on a device.

A `Queue` executes recorded [`CommandBuffer`] objects and provides convenience methods
for writing to [buffers](Queue::write_buffer) and [textures](Queue::write_texture).
It can be created along with a [`Device`] by calling [`Adapter::request_device`].

Corresponds to [WebGPU `GPUQueue`](https://gpuweb.github.io/gpuweb/#gpu-queue).

**Methods:**

- `fn write_buffer(self: &Self, buffer: &Buffer, offset: BufferAddress, data: &[u8])` - Copies the bytes of `data` into `buffer` starting at `offset`.
- `fn write_buffer_with(self: &Self, buffer: &Buffer, offset: BufferAddress, size: BufferSize) -> Option<QueueWriteBufferView>` - Prepares to write data to a buffer via a mapped staging buffer.
- `fn write_texture(self: &Self, texture: TexelCopyTextureInfo, data: &[u8], data_layout: TexelCopyBufferLayout, size: Extent3d)` - Copies the bytes of `data` into a texture.
- `fn submit<I>(self: &Self, command_buffers: I) -> SubmissionIndex` - Submits a series of finished command buffers for execution.
- `fn get_timestamp_period(self: &Self) -> f32` - Gets the amount of nanoseconds each tick of a timestamp query represents.
- `fn on_submitted_work_done<impl FnOnce() + Send + 'static>(self: &Self, callback: impl Trait)` - Registers a callback that is invoked when the previous [`Queue::submit`] finishes executing
- `fn as_hal<A>(self: &Self) -> Option<impl Trait>` - Get the [`wgpu_hal`] device from this `Queue`.
- `fn present(self: &Self, surface_texture: SurfaceTexture)` - Schedule a surface texture to be presented on the owning surface.
- `fn compact_blas(self: &Self, blas: &Blas) -> Blas` - Compact a BLAS, it must have had [`Blas::prepare_compaction_async`] called on it and had the

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`



## wgpu::api::queue::QueueWriteBufferView

*Struct*

A write-only view into a staging buffer.

This type is what [`Queue::write_buffer_with()`] returns.

**Methods:**

- `fn len(self: &Self) -> usize` - Returns the length of this view; the number of bytes to be written.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the view has a length of 0.
- `fn slice<'a, S>(self: &'a  mut Self, bounds: S) -> WriteOnly<'a, [u8]>` - Returns a [`WriteOnly`] reference to a portion of this.
- `fn copy_from_slice(self: & mut Self, src: &[u8])` - Copies all elements from src into `self`.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Drop**
  - `fn drop(self: & mut Self)`



## wgpu::api::queue::SubmissionIndex

*Struct*

Identifier for a particular call to [`Queue::submit`]. Can be used
as part of an argument to [`Device::poll`] to block for a particular
submission to finish.

This type is unique to the Rust API of `wgpu`.
There is no analogue in the WebGPU specification.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



