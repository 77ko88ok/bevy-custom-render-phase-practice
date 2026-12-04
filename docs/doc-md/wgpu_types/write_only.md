**wgpu_types > write_only**

# Module: write_only

## Contents

**Structs**

- [`WriteOnly`](#writeonly) - Like `&'a mut T`, but allows only write operations.
- [`WriteOnlyIter`](#writeonlyiter) - Iterator over the elements of [`WriteOnly<[T]>`][WriteOnly].

---

## wgpu_types::write_only::WriteOnly

*Struct*

Like `&'a mut T`, but allows only write operations.

This pointer type is obtained from [`BufferViewMut`] and
[`QueueWriteBufferView`].
It is an unfortunate necessity due to the fact that mapped GPU memory may be [write combining],
which means it cannot work normally with all of the things that Rust `&mut` access allows you to
do.

([`WriteOnly`] can also be used as an interface to write to *uninitialized* memory, but this is
not a feature which `wgpu` currently offers for GPU buffers.)

The methods of `WriteOnly<[T]>` are similar to those available for
[slice references, `&mut [T]`][primitive@slice],
with some changes to ownership intended to minimize the pain of explicit reborrowing.


[write combining]: https://en.wikipedia.org/wiki/Write_combining
[`BufferViewMut`]: ../wgpu/struct.BufferViewMut.html
[`QueueWriteBufferView`]: ../wgpu/struct.QueueWriteBufferView.html

**Generic Parameters:**
- 'a
- T

**Methods:**

- `fn len(self: &Self) -> usize` - Returns the length of the referenced slice; the number of elements that may be written.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the referenced slice has a length of 0.
- `fn slice<'b, S>(self: &'b  mut Self, bounds: S) -> WriteOnly<'b, [T]>` - Returns another slice reference borrowing from this one,
- `fn into_slice<S>(self: Self, bounds: S) -> Self` - Shrinks this slice reference in the same way as [`slice()`](Self::slice), but
- `fn write_iter<I>(self: Self, iter: I)` - Writes the items of `iter` into `self`.
- `fn fill(self: & mut Self, value: T)` - Writes copies of `value` to every element of `self`.
- `fn copy_from_slice(self: & mut Self, src: &[T])` - Copies all elements from src into `self`.
- `fn into_chunks<const N>(self: Self) -> (WriteOnly<'a, [[T; N]]>, WriteOnly<'a, [T]>)` - Splits this slice reference into `N`-element arrays, starting at the beginning of the slice,
- `fn split_at(self: Self, mid: usize) -> (WriteOnly<'a, [T]>, WriteOnly<'a, [T]>)` - Divides one write-only slice reference into two at an index.
- `fn split_at_checked(self: Self, mid: usize) -> Result<(Self, Self), Self>` - Divides one write-only slice reference into two at an index, returning [`Err`] if the
- `fn split_off<R>(self: & mut Self, range: R) -> Option<Self>` - Removes the subslice corresponding to the given range and returns a mutable reference to it.
- `fn split_off_first(self: & mut Self) -> Option<WriteOnly<'a, T>>` - Shrinks `self` to no longer refer to its first element, and returns a reference to that
- `fn split_off_last(self: & mut Self) -> Option<WriteOnly<'a, T>>` - Shrinks `self` to no longer refer to its last element, and returns a reference to that
- `fn cast_elements<U>(self: Self) -> WriteOnly<'a, [U]>` - Reinterprets a reference to `[T]` as a reference to `[U]`.
- `fn as_raw_element_ptr(self: & mut Self) -> NonNull<T>` - Returns a raw pointer to the first element of this [`WriteOnly`] slice reference.
- `fn new(ptr: NonNull<T>) -> Self` - Constructs a [`WriteOnly`] pointer from a raw pointer.
- `fn from_mut(reference: & mut T) -> Self` - Constructs a [`WriteOnly`] pointer from an ordinary read-write `&mut` reference.
- `fn write(self: Self, value: T)` - Writes `value` into the memory pointed to by `self`.
- `fn as_raw_ptr(self: & mut Self) -> NonNull<T>` - Returns a raw pointer to the memory this [`WriteOnly`] refers to.

**Traits:** Sync, Send

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter` - Produces an iterator over [`WriteOnly<T>`][WriteOnly] for each element of
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> Self` - Returns an empty slice reference, just like `<&mut [T]>::default()` would.
- **From**
  - `fn from(array_wo: WriteOnly<'b, [T; N]>) -> WriteOnly<'a, [T]>`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **From**
  - `fn from(reference: &'a  mut T) -> WriteOnly<'a, T>` - Equivalent to [`WriteOnly::from_mut()`].



## wgpu_types::write_only::WriteOnlyIter

*Struct*

Iterator over the elements of [`WriteOnly<[T]>`][WriteOnly].

It can be created by calling [`IntoIterator::into_iter()`] on a [`WriteOnly<[T]>`][WriteOnly].

See also [`WriteOnly::write_iter()`].

**Generic Parameters:**
- 'a
- T

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



