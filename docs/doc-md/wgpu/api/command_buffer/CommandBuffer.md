**wgpu > api > command_buffer > CommandBuffer**

# Module: api::command_buffer::CommandBuffer

## Contents

**Functions**

- [`map_buffer_on_submit`](#map_buffer_on_submit) - On submission, maps the buffer to host (CPU) memory, making it available

---

## wgpu::api::command_buffer::CommandBuffer::map_buffer_on_submit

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



