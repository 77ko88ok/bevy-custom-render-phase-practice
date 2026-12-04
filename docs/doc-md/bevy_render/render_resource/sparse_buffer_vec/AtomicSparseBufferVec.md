**bevy_render > render_resource > sparse_buffer_vec > AtomicSparseBufferVec**

# Module: render_resource::sparse_buffer_vec::AtomicSparseBufferVec

## Contents

**Functions**

- [`get`](#get) - Copies a value out of the buffer.
- [`set`](#set) - Sets the value at the given index.
- [`set_if_changed`](#set_if_changed) - Sets the value at an index that's already in range, without growing the buffer.

---

## bevy_render::render_resource::sparse_buffer_vec::AtomicSparseBufferVec::get

*Function*

Copies a value out of the buffer.

```rust
fn get(self: &Self, index: u32) -> T
```



## bevy_render::render_resource::sparse_buffer_vec::AtomicSparseBufferVec::set

*Function*

Sets the value at the given index.

If the index isn't in range of the buffer, this method panics.

Internally, the value is converted to its blob representation.

Note that this method is thread-safe and doesn't require `&mut self`.
It's your responsibility, however, to ensure synchronization; though
this method is memory-safe, it's possible for other threads to observe
partially-overwritten values if [`Self::get`] or similar methods are
called while the write operation is occurring.

```rust
fn set(self: &Self, index: u32, value: T)
```



## bevy_render::render_resource::sparse_buffer_vec::AtomicSparseBufferVec::set_if_changed

*Function*

Sets the value at an index that's already in range, without growing the buffer.

If the buffer already holds `value` there, this does nothing, leaving the element's dirty
bit clear so that a sparse update skips it.

Like [`Self::set`], this is thread-safe, doesn't require `&mut self`, and panics if the
index isn't in range.

```rust
fn set_if_changed(self: &Self, index: u32, value: T)
```



