**bevy_render > render_resource > buffer_vec > BufferVec**

# Module: render_resource::buffer_vec::BufferVec

## Contents

**Functions**

- [`push`](#push) - Adds a new value and returns its index.
- [`reserve`](#reserve) - Creates a [`Buffer`] on the [`RenderDevice`] with size
- [`write_buffer_range`](#write_buffer_range) - Queues writing of data from system RAM to VRAM using the [`RenderDevice`]

---

## bevy_render::render_resource::buffer_vec::BufferVec::push

*Function*

Adds a new value and returns its index.

```rust
fn push(self: & mut Self, value: T) -> usize
```



## bevy_render::render_resource::buffer_vec::BufferVec::reserve

*Function*

Creates a [`Buffer`] on the [`RenderDevice`] with size
at least `size_of::<T>() * capacity`, unless such a buffer already exists.

If a [`Buffer`] exists, but is too small, references to it will be discarded,
and a new [`Buffer`] will be created. Any previously created [`Buffer`]s
that are no longer referenced will be deleted by the [`RenderDevice`]
once it is done using them (typically 1-2 frames).

In addition to any [`BufferUsages`] provided when
the `BufferVec` was created, the buffer on the [`RenderDevice`]
is marked as [`BufferUsages::COPY_DST`](BufferUsages).

```rust
fn reserve(self: & mut Self, capacity: usize, device: &RenderDevice)
```



## bevy_render::render_resource::buffer_vec::BufferVec::write_buffer_range

*Function*

Queues writing of data from system RAM to VRAM using the [`RenderDevice`]
and the provided [`RenderQueue`].

If the buffer is not initialized on the GPU or the range is bigger than the capacity it will
return an error. You'll need to either reserve a new buffer which will lose data on the GPU
or create a new buffer and copy the old data to it.

This will only write the data contained in the given range. It is useful if you only want
to update a part of the buffer.

```rust
fn write_buffer_range(self: & mut Self, render_queue: &RenderQueue, range: Range<usize>) -> Result<(), WriteBufferRangeError>
```



