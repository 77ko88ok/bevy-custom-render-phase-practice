**wgpu > api > buffer > BufferViewMut**

# Module: api::buffer::BufferViewMut

## Contents

**Functions**

- [`copy_from_slice`](#copy_from_slice) - Copies all elements from src into `self`.
- [`slice`](#slice) - Returns a [`WriteOnly`] reference to a portion of this.

---

## wgpu::api::buffer::BufferViewMut::copy_from_slice

*Function*

Copies all elements from src into `self`.

The length of `src` must be the same as `self`.

This method is equivalent to
[`self.slice(..).copy_from_slice(src)`][WriteOnly::copy_from_slice].

```rust
fn copy_from_slice(self: & mut Self, src: &[u8])
```



## wgpu::api::buffer::BufferViewMut::slice

*Function*

Returns a [`WriteOnly`] reference to a portion of this.

`.slice(..)` can be used to access the whole data.

```rust
fn slice<'a, S>(self: &'a  mut Self, bounds: S) -> WriteOnly<'a, [u8]>
```



