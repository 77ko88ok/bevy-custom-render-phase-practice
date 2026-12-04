**tinyvec > slicevec**

# Module: slicevec

## Contents

**Structs**

- [`SliceVec`](#slicevec) - A slice-backed vector-like data structure.
- [`SliceVecDrain`](#slicevecdrain) - Draining iterator for [`SliceVec`]

---

## tinyvec::slicevec::SliceVec

*Struct*

A slice-backed vector-like data structure.

This is a very similar concept to `ArrayVec`, but instead
of the backing memory being an owned array, the backing
memory is a unique-borrowed slice. You can thus create
one of these structures "around" some slice that you're
working with to make it easier to manipulate.

* Has a fixed capacity (the initial slice size).
* Has a variable length.

**Generic Parameters:**
- 's
- T

**Methods:**

- `fn as_inner(self: &Self) -> &[T]` - Returns the reference to the inner slice of the `SliceVec`.
- `fn append(self: & mut Self, other: & mut Self)`
- `fn as_mut_ptr(self: & mut Self) -> *mut T` - A `*mut` pointer to the backing slice.
- `fn as_mut_slice(self: & mut Self) -> & mut [T]` - Performs a `deref_mut`, into unique slice form.
- `fn as_ptr(self: &Self) -> *const T` - A `*const` pointer to the backing slice.
- `fn as_slice(self: &Self) -> &[T]` - Performs a `deref`, into shared slice form.
- `fn capacity(self: &Self) -> usize` - The capacity of the `SliceVec`.
- `fn clear(self: & mut Self)` - Truncates the `SliceVec` down to length 0.
- `fn drain<'p, R>(self: &'p  mut Self, range: R) -> SliceVecDrain<'p, 's, T>` - Creates a draining iterator that removes the specified range in the vector
- `fn extend_from_slice(self: & mut Self, sli: &[T])`
- `fn fill<I>(self: & mut Self, iter: I) -> <I as >::IntoIter` - Fill the vector until its capacity has been reached.
- `fn from_slice_len(data: &'s  mut [T], len: usize) -> Self` - Wraps up a slice and uses the given length as the initial length.
- `fn insert(self: & mut Self, index: usize, item: T)` - Inserts an item at the position given, moving all following elements +1
- `fn is_empty(self: &Self) -> bool` - Checks if the length is 0.
- `fn is_full(self: &Self) -> bool` - Checks if the length is equal to capacity.
- `fn len(self: &Self) -> usize` - The length of the `SliceVec` (in elements).
- `fn pop(self: & mut Self) -> Option<T>` - Remove and return the last element of the vec, if there is one.
- `fn push(self: & mut Self, val: T)` - Place an element onto the end of the vec.
- `fn remove(self: & mut Self, index: usize) -> T` - Removes the item at `index`, shifting all others down by one index.
- `fn resize(self: & mut Self, new_len: usize, new_val: T)` - As [`resize_with`](SliceVec::resize_with)
- `fn resize_with<F>(self: & mut Self, new_len: usize, f: F)` - Resize the vec to the new length.
- `fn retain<F>(self: & mut Self, acceptable: F)` - Walk the vec and keep only the elements that pass the predicate given.
- `fn set_len(self: & mut Self, new_len: usize)` - Forces the length of the vector to `new_len`.
- `fn split_off<'a>(self: &'a  mut Self, at: usize) -> SliceVec<'s, T>` - Splits the collection at the point given.
- `fn swap_remove(self: & mut Self, index: usize) -> T` - Remove an element, swapping the end of the vec into its place.
- `fn truncate(self: & mut Self, new_len: usize)` - Reduces the vec's length to the given value.
- `fn try_from_slice_len(data: &'s  mut [T], len: usize) -> Option<Self>` - Wraps a slice, using the given length as the starting length.

**Traits:** Eq

**Trait Implementations:**

- **Octal**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **BorrowMut**
  - `fn borrow_mut(self: & mut Self) -> & mut [T]`
- **LowerExp**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **Borrow**
  - `fn borrow(self: &Self) -> &[T]`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[T]`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut [T]`
- **Binary**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **From**
  - `fn from(a: &'s  mut A) -> Self` - Calls `AsRef::as_mut` then uses the full slice as the initial length.
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **From**
  - `fn from(data: &'s  mut [T]) -> Self` - Uses the full slice as the initial length.
- **PartialEq**
  - `fn eq(self: &Self, other: &&[T]) -> bool`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: I) -> & mut <Self as >::Output`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Index**
  - `fn index(self: &Self, index: I) -> &<Self as >::Output`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Default**
  - `fn default() -> Self`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **UpperExp**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Pointer**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`



## tinyvec::slicevec::SliceVecDrain

*Struct*

Draining iterator for [`SliceVec`]

See [`SliceVec::drain`](SliceVec::drain)

**Generic Parameters:**
- 'p
- 's
- T

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
- **Drop**
  - `fn drop(self: & mut Self)`



