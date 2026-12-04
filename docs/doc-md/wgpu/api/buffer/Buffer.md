**wgpu > api > buffer > Buffer**

# Module: api::buffer::Buffer

## Contents

**Functions**

- [`destroy`](#destroy) - Destroy the associated native resources as soon as possible.
- [`get_mapped_range`](#get_mapped_range) - Gain read-only access to the bytes of a [mapped] [`Buffer`].
- [`get_mapped_range_mut`](#get_mapped_range_mut) - Gain write access to the bytes of a [mapped] [`Buffer`].
- [`map_async`](#map_async) - Map the buffer to host (CPU) memory, making it available for reading or writing via
- [`slice`](#slice) - Returns a [`BufferSlice`] referring to the portion of `self`'s contents
- [`unmap`](#unmap) - Unmaps the buffer from host memory.

---

## wgpu::api::buffer::Buffer::destroy

*Function*

Destroy the associated native resources as soon as possible.

```rust
fn destroy(self: &Self)
```



## wgpu::api::buffer::Buffer::get_mapped_range

*Function*

Gain read-only access to the bytes of a [mapped] [`Buffer`].

Returns a [`BufferView`] referring to the buffer range represented by
`self`. See the documentation for [`BufferView`] for details.

`bounds` may be less than the bounds passed to [`Self::map_async()`],
and multiple views may be obtained and used simultaneously as long as they do not overlap.

This can also be performed using [`BufferSlice::get_mapped_range()`].

# Errors

- If `bounds` is outside of the bounds of `self`.
- If `bounds` does not start at a multiple of [`MAP_ALIGNMENT`].
- If `bounds` has a length that is not a multiple of 4 greater than 0.
- If the buffer to which `self` refers is not currently [mapped].
- If you try to create a view which overlaps an existing [`BufferViewMut`].

[mapped]: Buffer#mapping-buffers

```rust
fn get_mapped_range<S>(self: &Self, bounds: S) -> Result<BufferView, MapRangeError>
```



## wgpu::api::buffer::Buffer::get_mapped_range_mut

*Function*

Gain write access to the bytes of a [mapped] [`Buffer`].

Returns a [`BufferViewMut`] referring to the buffer range represented by
`self`. See the documentation for [`BufferViewMut`] for more details.

`bounds` may be less than the bounds passed to [`Self::map_async()`],
and multiple views may be obtained and used simultaneously as long as they do not overlap.

This can also be performed using [`BufferSlice::get_mapped_range_mut()`].

# Errors

- If `bounds` is outside of the bounds of `self`.
- If `bounds` does not start at a multiple of [`MAP_ALIGNMENT`].
- If `bounds` has a length that is not a multiple of 4 greater than 0.
- If the buffer to which `self` refers is not currently [mapped].
- If you try to create a view which overlaps an existing [`BufferView`] or [`BufferViewMut`].

[mapped]: Buffer#mapping-buffers

```rust
fn get_mapped_range_mut<S>(self: &Self, bounds: S) -> Result<BufferViewMut, MapRangeError>
```



## wgpu::api::buffer::Buffer::map_async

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

This can also be performed using [`BufferSlice::map_async()`].

# Panics

- If the buffer is already mapped.
- If the buffer’s [`BufferUsages`] do not allow the requested [`MapMode`].
- If `bounds` is outside of the bounds of `self`.
- If `bounds` does not start at a multiple of [`MAP_ALIGNMENT`].
- If `bounds` has a length that is not a multiple of 4 greater than 0.

[CEmbos]: CommandEncoder::map_buffer_on_submit
[CBmbos]: CommandBuffer::map_buffer_on_submit
[RPmbos]: RenderPass::map_buffer_on_submit
[CPmbos]: ComputePass::map_buffer_on_submit
[q::s]: Queue::submit
[i::p_a]: Instance::poll_all
[d::p]: Device::poll

```rust
fn map_async<S, impl FnOnce(Result<(), BufferAsyncError>) + WasmNotSend + 'static>(self: &Self, mode: MapMode, bounds: S, callback: impl Trait)
```



## wgpu::api::buffer::Buffer::slice

*Function*

Returns a [`BufferSlice`] referring to the portion of `self`'s contents
indicated by `bounds`. Regardless of what sort of data `self` stores,
`bounds` start and end are given in bytes.

A [`BufferSlice`] can be used to supply vertex and index data, or to map
buffer contents for access from the CPU. See the [`BufferSlice`]
documentation for details.

The `range` argument can be half or fully unbounded: for example,
`buffer.slice(..)` refers to the entire buffer, and `buffer.slice(n..)`
refers to the portion starting at the `n`th byte and extending to the
end of the buffer.

# Panics

- If `bounds` is outside of the bounds of `self`.

```rust
fn slice<S>(self: &Self, bounds: S) -> BufferSlice
```



## wgpu::api::buffer::Buffer::unmap

*Function*

Unmaps the buffer from host memory.

This terminates the effect of all previous [`map_async()`](Self::map_async) operations and
makes the buffer available for use by the GPU again.

```rust
fn unmap(self: &Self)
```



