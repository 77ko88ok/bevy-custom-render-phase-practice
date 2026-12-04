**bevy_render > render_resource > buffer_vec > PartialBufferVec**

# Module: render_resource::buffer_vec::PartialBufferVec

## Contents

**Functions**

- [`clear`](#clear) - Clears out the buffer, setting both the number of CPU-initialized
- [`len`](#len) - Returns the total number of elements, both initialized and
- [`push_init`](#push_init) - Pushes an element with the given value to the buffer and returns its
- [`push_multiple_uninit`](#push_multiple_uninit) - Pushes the given number of uninitialized elements to the end of the list

---

## bevy_render::render_resource::buffer_vec::PartialBufferVec::clear

*Function*

Clears out the buffer, setting both the number of CPU-initialized
elements and extra uninitialized trailing elements to 0.

```rust
fn clear(self: & mut Self)
```



## bevy_render::render_resource::buffer_vec::PartialBufferVec::len

*Function*

Returns the total number of elements, both initialized and
uninitialized, in this buffer.

That is, this method returns the sum of the number of initialized values
that the CPU pushed and the number of trailing uninitialized elements
that have been allocated.

```rust
fn len(self: &Self) -> usize
```



## bevy_render::render_resource::buffer_vec::PartialBufferVec::push_init

*Function*

Pushes an element with the given value to the buffer and returns its
index.

Since this element is initialized by the CPU, and all CPU-initialized
elements must precede any trailing uninitialized elements, this method
panics in debug mode if [`Self::push_multiple_uninit`] has been called
since the last call to [`Self::clear`].

```rust
fn push_init(self: & mut Self, value: T) -> usize
```



## bevy_render::render_resource::buffer_vec::PartialBufferVec::push_multiple_uninit

*Function*

Pushes the given number of uninitialized elements to the end of the list
and returns the index of the first such element that was pushed.

After calling this method with a nonzero `count`, it's no longer legal
to call [`Self::push_init`] without calling [`Self::clear`] first.

```rust
fn push_multiple_uninit(self: & mut Self, count: usize) -> usize
```



