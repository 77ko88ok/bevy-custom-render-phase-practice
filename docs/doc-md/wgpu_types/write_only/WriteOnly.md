**wgpu_types > write_only > WriteOnly**

# Module: write_only::WriteOnly

## Contents

**Functions**

- [`as_raw_element_ptr`](#as_raw_element_ptr) - Returns a raw pointer to the first element of this [`WriteOnly`] slice reference.
- [`as_raw_ptr`](#as_raw_ptr) - Returns a raw pointer to the memory this [`WriteOnly`] refers to.
- [`copy_from_slice`](#copy_from_slice) - Copies all elements from src into `self`.
- [`from_mut`](#from_mut) - Constructs a [`WriteOnly`] pointer from an ordinary read-write `&mut` reference.
- [`into_chunks`](#into_chunks) - Splits this slice reference into `N`-element arrays, starting at the beginning of the slice,
- [`into_slice`](#into_slice) - Shrinks this slice reference in the same way as [`slice()`](Self::slice), but
- [`new`](#new) - Constructs a [`WriteOnly`] pointer from a raw pointer.
- [`slice`](#slice) - Returns another slice reference borrowing from this one,
- [`write_iter`](#write_iter) - Writes the items of `iter` into `self`.

---

## wgpu_types::write_only::WriteOnly::as_raw_element_ptr

*Function*

Returns a raw pointer to the first element of this [`WriteOnly`] slice reference.

See [`WriteOnly::as_raw_ptr()`] for information on how this pointer is, or is not,
sound to use.

```rust
fn as_raw_element_ptr(self: & mut Self) -> NonNull<T>
```



## wgpu_types::write_only::WriteOnly::as_raw_ptr

*Function*

Returns a raw pointer to the memory this [`WriteOnly`] refers to.

This operation may be used to manually perform writes in situations where the safe API of
[`WriteOnly`] is not sufficient, e.g. for random access from multiple threads.

You must take care when using this pointer:

* The `WriteOnly` type makes no guarantee that the memory pointed to by this pointer is
  readable or initialized. Therefore, it must not be converted to `&mut T`, nor read any
  other way.
* You may not write an invalid value unless you also overwrite it with a valid value
  later. That is, you may not make the memory less initialized than it already was.

See also [`as_raw_element_ptr()`][WriteOnly::as_raw_element_ptr], which returns a pointer
to the first element of a slice.

[write combining]: https://en.wikipedia.org/wiki/Write_combining

```rust
fn as_raw_ptr(self: & mut Self) -> NonNull<T>
```



## wgpu_types::write_only::WriteOnly::copy_from_slice

*Function*

Copies all elements from src into `self`.

# Panics

Panics if the length of `src` is not the same as `self`.

# Example

```
# use wgpu_types as wgpu;
// Ordinarily you would get a `WriteOnly` from `wgpu::Buffer` instead.
let mut buf = vec![0; 5];
let mut wo = wgpu::WriteOnly::from_mut(buf.as_mut_slice());

wo.copy_from_slice(&[2, 3, 5, 7, 11]);

assert_eq!(*buf, [2, 3, 5, 7, 11]);

```rust
fn copy_from_slice(self: & mut Self, src: &[T])
```



## wgpu_types::write_only::WriteOnly::from_mut

*Function*

Constructs a [`WriteOnly`] pointer from an ordinary read-write `&mut` reference.

This may be used to write code which can write either to a mapped GPU buffer or
normal memory.

# Example

```
# use wgpu_types as wgpu;
fn write_numbers(slice: wgpu::WriteOnly<[u32]>) {
    for (i, mut elem) in slice.into_iter().enumerate() {
        elem.write(i as u32);
    }
}

let mut buf: [u32; 4] = [0; 4];
write_numbers(wgpu::WriteOnly::from_mut(&mut buf));
assert_eq!(buf, [0, 1, 2, 3]);
```

```rust
fn from_mut(reference: & mut T) -> Self
```



## wgpu_types::write_only::WriteOnly::into_chunks

*Function*

Splits this slice reference into `N`-element arrays, starting at the beginning of the slice,
and a reference to the remainder with length strictly less than `N`.

This method is analogous to [`<[T]>::as_chunks_mut()`][slice::as_chunks_mut]
but for `WriteOnly<[T]>` access.
(It takes ownership instead of `&mut self` in order to avoid reborrowing issues.
Use [`.slice(..)`][Self::slice] first if reborrowing is needed.)

# Panics

Panics if `N` is zero.

# Example

`into_chunks()` is useful for writing a sequence of elements from CPU memory to GPU memory
when a transformation is required.
(If a transformation is not required, use [`WriteOnly::copy_from_slice()`].)

```
# use wgpu_types as wgpu;
fn write_text_as_chars(text: &str, output: wgpu::WriteOnly<[u8]>) {
    let (mut output, _remainder) = output.into_chunks::<{ size_of::<u32>() }>();
    output.write_iter(text.chars().map(|ch| (ch as u32).to_ne_bytes()));
}
#
# let mut buf = [255; 8];
# write_text_as_chars("hi", wgpu::WriteOnly::from_mut(buf.as_mut_slice()));
# assert_eq!(
#     buf,
#     [
#          u32::from(b'h').to_ne_bytes(),
#          u32::from(b'i').to_ne_bytes(),
#     ].as_flattened(),
# );
```

```rust
fn into_chunks<const N>(self: Self) -> (WriteOnly<'a, [[T; N]]>, WriteOnly<'a, [T]>)
```



## wgpu_types::write_only::WriteOnly::into_slice

*Function*

Shrinks this slice reference in the same way as [`slice()`](Self::slice), but
consumes `self` and returns a slice reference with the same lifetime,
instead of a shorter lifetime.

```rust
fn into_slice<S>(self: Self, bounds: S) -> Self
```



## wgpu_types::write_only::WriteOnly::new

*Function*

Constructs a [`WriteOnly`] pointer from a raw pointer.

# Safety

By calling [`WriteOnly::new()`], you are giving safe code the opportunity to write to
this memory if it is given the resulting [`WriteOnly`]. Therefore:

* `ptr` must be valid for ordinary, non-`volatile`, writes.
  (It need not be valid for reads, including reads that occur as part of atomic operations
  — that’s the whole point.)
* `ptr` must be aligned to at least the alignment of the type `T`.
* No other accesses to the memory pointed to by `ptr` may be performed until the
  lifetime `'a` ends. (Similar to
  [the conditions to construct `&'a mut T`][std::ptr#pointer-to-reference-conversion].)

The memory pointed to need not contain a valid `T`, but if it does, it still will after
the `WriteOnly` pointer is used; that is, safe (or sound unsafe) use of `WriteOnly` will not
“de-initialize” the memory.

```rust
fn new(ptr: NonNull<T>) -> Self
```



## wgpu_types::write_only::WriteOnly::slice

*Function*

Returns another slice reference borrowing from this one,
covering a sub-range and with a shorter lifetime.

You can also use `.slice(..)` to perform an explicit reborrow without shrinking.

See also [`into_slice()`][Self::into_slice] when the same lifetime is needed.

# Example

```
# use wgpu_types as wgpu;
// Ordinarily you would get a `WriteOnly` from `wgpu::Buffer` instead.
let mut data: [u8; 9] = [0; 9];
let mut wo = wgpu::WriteOnly::from_mut(data.as_mut_slice());

wo.slice(..3).copy_from_slice(&[1, 2, 3]);
wo.slice(3..6).copy_from_slice(&[4, 5, 6]);
wo.slice(6..).copy_from_slice(&[7, 8, 9]);

assert_eq!(data, [1, 2, 3, 4, 5, 6, 7, 8, 9]);
```

```rust
fn slice<'b, S>(self: &'b  mut Self, bounds: S) -> WriteOnly<'b, [T]>
```



## wgpu_types::write_only::WriteOnly::write_iter

*Function*

Writes the items of `iter` into `self`.

The iterator must produce exactly `self.len()` items.

If the items are in a slice, use [`copy_from_slice()`][Self::copy_from_slice] instead.

# Panics

Panics if `iter` produces more or fewer items than `self.len()`.

# Example

```
# use wgpu_types as wgpu;
// Ordinarily you would get a `WriteOnly` from `wgpu::Buffer` instead.
let mut buf: [u8; 10] = [0; 10];
let wo = wgpu::WriteOnly::from_mut(buf.as_mut_slice());

wo.write_iter((1..).take(10));

assert_eq!(buf, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
```

```rust
fn write_iter<I>(self: Self, iter: I)
```



