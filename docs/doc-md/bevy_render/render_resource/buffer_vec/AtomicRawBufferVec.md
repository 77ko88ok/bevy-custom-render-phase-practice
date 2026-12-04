**bevy_render > render_resource > buffer_vec > AtomicRawBufferVec**

# Module: render_resource::buffer_vec::AtomicRawBufferVec

## Contents

**Functions**

- [`get`](#get) - Copies a value out of the buffer.
- [`reserve`](#reserve) - Creates a [`Buffer`] on the [`RenderDevice`] with size

---

## bevy_render::render_resource::buffer_vec::AtomicRawBufferVec::get

*Function*

Copies a value out of the buffer.

```rust
fn get(self: &Self, index: u32) -> T
```



## bevy_render::render_resource::buffer_vec::AtomicRawBufferVec::reserve

*Function*

Creates a [`Buffer`] on the [`RenderDevice`] with size
at least `size_of::<T>() * capacity`, unless a such a buffer already exists.

If a [`Buffer`] exists, but is too small, references to it will be discarded,
and a new [`Buffer`] will be created. Any previously created [`Buffer`]s
that are no longer referenced will be deleted by the [`RenderDevice`]
once it is done using them (typically 1-2 frames).

In addition to any [`BufferUsages`] provided when
the `AtomicRawBufferVec` was created, the buffer on the [`RenderDevice`]
is marked as [`BufferUsages::COPY_DST`](BufferUsages).

```rust
fn reserve(self: & mut Self, capacity: usize, device: &RenderDevice)
```



