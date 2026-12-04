**wgpu > api > queue > Queue**

# Module: api::queue::Queue

## Contents

**Functions**

- [`get_timestamp_period`](#get_timestamp_period) - Gets the amount of nanoseconds each tick of a timestamp query represents.
- [`present`](#present) - Schedule a surface texture to be presented on the owning surface.
- [`submit`](#submit) - Submits a series of finished command buffers for execution.
- [`write_buffer`](#write_buffer) - Copies the bytes of `data` into `buffer` starting at `offset`.
- [`write_buffer_with`](#write_buffer_with) - Prepares to write data to a buffer via a mapped staging buffer.
- [`write_texture`](#write_texture) - Copies the bytes of `data` into a texture.

---

## wgpu::api::queue::Queue::get_timestamp_period

*Function*

Gets the amount of nanoseconds each tick of a timestamp query represents.

Returns zero if timestamp queries are unsupported.

Timestamp values are represented in nanosecond values on WebGPU, see <https://gpuweb.github.io/gpuweb/#timestamp>
Therefore, this is always 1.0 on the web, but on wgpu-core a manual conversion is required.

```rust
fn get_timestamp_period(self: &Self) -> f32
```



## wgpu::api::queue::Queue::present

*Function*

Schedule a surface texture to be presented on the owning surface.

Should be called after any work on the texture is submitted via [`Queue::submit`].
If no work was submitted, the texture will be cleared automatically before presenting.

# Platform dependent behavior

On Wayland, `present` will attach a `wl_buffer` to the underlying `wl_surface` and commit the new surface
state. If it is desired to do things such as request a frame callback, scale the surface using the viewporter
or synchronize other double buffered state, then these operations should be done before the call to `present`.

```rust
fn present(self: &Self, surface_texture: SurfaceTexture)
```



## wgpu::api::queue::Queue::submit

*Function*

Submits a series of finished command buffers for execution.

```rust
fn submit<I>(self: &Self, command_buffers: I) -> SubmissionIndex
```



## wgpu::api::queue::Queue::write_buffer

*Function*

Copies the bytes of `data` into `buffer` starting at `offset`.

The data must be written fully in-bounds, that is, `offset + data.len() <= buffer.len()`.

# Performance considerations

* Calls to `write_buffer()` do *not* submit the transfer to the GPU
  immediately. They begin GPU execution only on the next call to
  [`Queue::submit()`], just before the explicitly submitted commands.
  To get a set of scheduled transfers started immediately,
  it's fine to call `submit` with no command buffers at all:

  ```no_run
  # let queue: wgpu::Queue = todo!();
  # let buffer: wgpu::Buffer = todo!();
  # let data = [0u8];
  queue.write_buffer(&buffer, 0, &data);
  queue.submit([]);
  ```

  However, `data` will be immediately copied into staging memory, so the
  caller may discard it any time after this call completes.

* Consider using [`Queue::write_buffer_with()`] instead.
  That method allows you to prepare your data directly within the staging
  memory, rather than first placing it in a separate `[u8]` to be copied.
  That is, `queue.write_buffer(b, offset, data)` is approximately equivalent
  to `queue.write_buffer_with(b, offset, data.len()).copy_from_slice(data)`,
  so use `write_buffer_with()` if you can do something smarter than that
  [`copy_from_slice()`](slice::copy_from_slice). However, for small values
  (e.g. a typical uniform buffer whose contents come from a `struct`),
  there will likely be no difference, since the compiler will be able to
  optimize out unnecessary copies regardless.

* Currently on native platforms, for both of these methods, the staging
  memory will be a new allocation. This will then be released after the
  next submission finishes. To entirely avoid short-lived allocations, you might
  be able to use [`StagingBelt`](crate::util::StagingBelt),
  or buffers you explicitly create, map, and unmap yourself.

```rust
fn write_buffer(self: &Self, buffer: &Buffer, offset: BufferAddress, data: &[u8])
```



## wgpu::api::queue::Queue::write_buffer_with

*Function*

Prepares to write data to a buffer via a mapped staging buffer.

This operation allocates a temporary buffer and then returns a
[`QueueWriteBufferView`], which

* dereferences to a `[u8]` of length `size`, and
* when dropped, schedules a copy of its contents into `buffer` at `offset`.

Therefore, this obtains the same result as [`Queue::write_buffer()`], but may
allow you to skip one allocation and one copy of your data, if you are able to
assemble your data directly into the returned [`QueueWriteBufferView`] instead of
into a separate allocation like a [`Vec`](alloc::vec::Vec) first.

The data must be written fully in-bounds, that is, `offset + size <= buffer.len()`.

# Performance considerations

* For small data not separately heap-allocated, there is no advantage of this
  over [`Queue::write_buffer()`].

* Reading from the returned view may be slow, and will not yield the current
  contents of `buffer`. You should treat it as “write-only”.

* Dropping the [`QueueWriteBufferView`] does *not* submit the
  transfer to the GPU immediately. The transfer begins only on the next
  call to [`Queue::submit()`] after the view is dropped, just before the
  explicitly submitted commands. To get a set of scheduled transfers started
  immediately, it's fine to call `queue.submit([])` with no command buffers at all.

* Currently on native platforms, the staging memory will be a new allocation, which will
  then be released after the next submission finishes. To entirely avoid short-lived
  allocations, you might be able to use [`StagingBelt`](crate::util::StagingBelt),
  or buffers you explicitly create, map, and unmap yourself.

```rust
fn write_buffer_with(self: &Self, buffer: &Buffer, offset: BufferAddress, size: BufferSize) -> Option<QueueWriteBufferView>
```



## wgpu::api::queue::Queue::write_texture

*Function*

Copies the bytes of `data` into a texture.

* `data` contains the texels to be written, which must be in
  [the same format as the texture](TextureFormat).
* `data_layout` describes the memory layout of `data`, which does not necessarily
  have to have tightly packed rows.
* `texture` specifies the texture to write into, and the location within the
  texture (coordinate offset, mip level) that will be overwritten.
* `size` is the size, in texels, of the region to be written.

This method fails if `size` overruns the size of `texture`, or if `data` is too short.

# Performance considerations

This operation has the same performance considerations as [`Queue::write_buffer()`];
see its documentation for details.

However, since there is no “mapped texture” like a mapped buffer,
alternate techniques for writing to textures will generally consist of first copying
the data to a buffer, then using [`CommandEncoder::copy_buffer_to_texture()`], or in
some cases a compute shader, to copy texels from that buffer to the texture.

```rust
fn write_texture(self: &Self, texture: TexelCopyTextureInfo, data: &[u8], data_layout: TexelCopyBufferLayout, size: Extent3d)
```



