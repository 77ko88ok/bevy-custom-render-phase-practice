**wgpu > api > buffer > BufferSlice**

# Module: api::buffer::BufferSlice

## Contents

**Functions**

- [`buffer`](#buffer) - Returns the buffer this is a slice of.
- [`get_mapped_range`](#get_mapped_range) - Gain read-only access to the bytes of a [mapped] [`Buffer`].
- [`get_mapped_range_mut`](#get_mapped_range_mut) - Gain write-only access to the bytes of a [mapped] [`Buffer`].
- [`map_async`](#map_async) - Map the buffer to host (CPU) memory, making it available for reading or writing via

---

## wgpu::api::buffer::BufferSlice::buffer

*Function*

Returns the buffer this is a slice of.

You should usually not need to call this, and if you received the buffer from code you
do not control, you should refrain from accessing the buffer outside the bounds of the
slice. Nevertheless, it’s possible to get this access, so this method makes it simple.

```rust
fn buffer(self: &Self) -> &'a Buffer
```



## wgpu::api::buffer::BufferSlice::get_mapped_range

*Function*

Gain read-only access to the bytes of a [mapped] [`Buffer`].

Returns a [`BufferView`] referring to the buffer range represented by
`self`. See the documentation for [`BufferView`] for details.

Multiple views may be obtained and used simultaneously as long as they are from
non-overlapping slices.

This can also be performed using [`Buffer::get_mapped_range()`].

# Errors

- If the beginning of this slice is not aligned to [`MAP_ALIGNMENT`] within the buffer.
- If the length of this slice is not a multiple of 4.
- If the buffer to which `self` refers is not currently [mapped].
- If you try to create a view which overlaps an existing [`BufferViewMut`].

[mapped]: Buffer#mapping-buffers

```rust
fn get_mapped_range(self: &Self) -> Result<BufferView, MapRangeError>
```



## wgpu::api::buffer::BufferSlice::get_mapped_range_mut

*Function*

Gain write-only access to the bytes of a [mapped] [`Buffer`].

Returns a [`BufferViewMut`] referring to the buffer range represented by
`self`. See the documentation for [`BufferViewMut`] for more details.

Multiple views may be obtained and used simultaneously as long as they are from
non-overlapping slices.

This can also be performed using [`Buffer::get_mapped_range_mut()`].

# Errors

- If the beginning of this slice is not aligned to [`MAP_ALIGNMENT`] within the buffer.
- If the length of this slice is not a multiple of 4.
- If the buffer to which `self` refers is not currently [mapped].
- If you try to create a view which overlaps an existing [`BufferView`] or [`BufferViewMut`].

[mapped]: Buffer#mapping-buffers

```rust
fn get_mapped_range_mut(self: &Self) -> Result<BufferViewMut, MapRangeError>
```



## wgpu::api::buffer::BufferSlice::map_async

*Function*

Map the buffer to host (CPU) memory, making it available for reading or writing via
[`get_mapped_range()`](Self::get_mapped_range). The buffer becomes accessible once the
`callback` is invoked with [`Ok`].

Use this when you want to map the buffer immediately. If you need to submit GPU work that
uses the buffer before mapping it, use `map_buffer_on_submit` on
[`CommandEncoder`][CEmbos], [`CommandBuffer`][CBmbos], [`RenderPass`][RPmbos], or
[`ComputePass`][CPmbos] to schedule the mapping after submission. This avoids extra calls to
[`Buffer::map_async()`] or [`BufferSlice::map_async()`] and lets you initiate mapping from a
more convenient place.

For the callback to run, either [`queue.submit(..)`][q::s], [`instance.poll_all(..)`][i::p_a],
or [`device.poll(..)`][d::p] must be called elsewhere in the runtime, possibly integrated into
an event loop or run on a separate thread.

The callback runs on the thread that first calls one of the above functions after the GPU work
completes. There are no restrictions on the code you can run in the callback; however, on native
the polling call will not return until the callback finishes, so keep callbacks short (set flags,
send messages, etc.).

While a buffer is mapped, it cannot be used by other commands; at any time, either the GPU or
the CPU has exclusive access to the buffer’s contents.

This can also be performed using [`Buffer::map_async()`].

# Panics

- If the buffer’s [`BufferUsages`] do not allow the requested [`MapMode`].
- If the beginning of this slice is not aligned to [`MAP_ALIGNMENT`] within the buffer.
- If the length of this slice is not a multiple of 4.

[CEmbos]: CommandEncoder::map_buffer_on_submit
[CBmbos]: CommandBuffer::map_buffer_on_submit
[RPmbos]: RenderPass::map_buffer_on_submit
[CPmbos]: ComputePass::map_buffer_on_submit
[q::s]: Queue::submit
[i::p_a]: Instance::poll_all
[d::p]: Device::poll

```rust
fn map_async<impl FnOnce(Result<(), BufferAsyncError>) + WasmNotSend + 'static>(self: &Self, mode: MapMode, callback: impl Trait)
```



