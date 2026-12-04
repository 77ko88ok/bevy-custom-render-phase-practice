**wgpu > api > compute_pass > ComputePass**

# Module: api::compute_pass::ComputePass

## Contents

**Functions**

- [`dispatch_workgroups`](#dispatch_workgroups) - Dispatches compute work operations.
- [`forget_lifetime`](#forget_lifetime) - Drops the lifetime relationship to the parent command encoder, making usage of
- [`map_buffer_on_submit`](#map_buffer_on_submit) - On submission, maps the buffer to host (CPU) memory, making it available
- [`set_bind_group`](#set_bind_group) - Sets the active bind group for a given bind group index. The bind group layout

---

## wgpu::api::compute_pass::ComputePass::dispatch_workgroups

*Function*

Dispatches compute work operations.

`x`, `y` and `z` denote the number of work groups to dispatch in each dimension.

```rust
fn dispatch_workgroups(self: & mut Self, x: u32, y: u32, z: u32)
```



## wgpu::api::compute_pass::ComputePass::forget_lifetime

*Function*

Drops the lifetime relationship to the parent command encoder, making usage of
the encoder while this pass is recorded a run-time error instead.

Attention: As long as the compute pass has not been ended, any mutating operation on the parent
command encoder will cause a run-time error and invalidate it!
By default, the lifetime constraint prevents this, but it can be useful
to handle this at run time, such as when storing the pass and encoder in the same
data structure.

This operation has no effect on pass recording.
It's a safe operation, since [`CommandEncoder`] is in a locked state as long as the pass is active
regardless of the lifetime constraint or its absence.

```rust
fn forget_lifetime(self: Self) -> ComputePass<'static>
```



## wgpu::api::compute_pass::ComputePass::map_buffer_on_submit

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



## wgpu::api::compute_pass::ComputePass::set_bind_group

*Function*

Sets the active bind group for a given bind group index. The bind group layout
in the active pipeline when the `dispatch_workgroups()` function is called must match the layout of this bind group.

If the bind group have dynamic offsets, provide them in the binding order.
These offsets have to be aligned to [`Limits::min_uniform_buffer_offset_alignment`]
or [`Limits::min_storage_buffer_offset_alignment`] appropriately.

```rust
fn set_bind_group<'a, BG>(self: & mut Self, index: u32, bind_group: BG, offsets: &[DynamicOffset])
```



