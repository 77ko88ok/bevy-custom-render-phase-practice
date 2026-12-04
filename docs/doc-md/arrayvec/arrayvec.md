**arrayvec > arrayvec**

# Module: arrayvec

## Contents

**Structs**

- [`ArrayVec`](#arrayvec) - A vector with a fixed capacity.
- [`Drain`](#drain) - A draining iterator for `ArrayVec`.
- [`IntoIter`](#intoiter) - By-value iterator for `ArrayVec`.

---

## arrayvec::arrayvec::ArrayVec

*Struct*

A vector with a fixed capacity.

The `ArrayVec` is a vector backed by a fixed size array. It keeps track of
the number of initialized elements. The `ArrayVec<T, CAP>` is parameterized
by `T` for the element type and `CAP` for the maximum capacity.

`CAP` is of type `usize` but is range limited to `u32::MAX` (or `u16::MAX` on 16-bit targets);
attempting to create larger arrayvecs with larger capacity will panic.

The vector is a contiguous value (storing the elements inline) that you can store directly on
the stack if needed.

It offers a simple API but also dereferences to a slice, so that the full slice API is
available. The ArrayVec can be converted into a by value iterator.

**Generic Parameters:**
- T
- const CAP

**Methods:**

- `fn new() -> ArrayVec<T, CAP>` - Create a new empty `ArrayVec`.
- `fn new_const() -> ArrayVec<T, CAP>` - Create a new empty `ArrayVec` (const fn).
- `fn len(self: &Self) -> usize` - Return the number of elements in the `ArrayVec`.
- `fn is_empty(self: &Self) -> bool` - Returns whether the `ArrayVec` is empty.
- `fn capacity(self: &Self) -> usize` - Return the capacity of the `ArrayVec`.
- `fn is_full(self: &Self) -> bool` - Return true if the `ArrayVec` is completely filled to its capacity, false otherwise.
- `fn remaining_capacity(self: &Self) -> usize` - Returns the capacity left in the `ArrayVec`.
- `fn push(self: & mut Self, element: T)` - Push `element` to the end of the vector.
- `fn try_push(self: & mut Self, element: T) -> Result<(), CapacityError<T>>` - Push `element` to the end of the vector.
- `fn push_unchecked(self: & mut Self, element: T)` - Push `element` to the end of the vector without checking the capacity.
- `fn truncate(self: & mut Self, new_len: usize)` - Shortens the vector, keeping the first `len` elements and dropping
- `fn clear(self: & mut Self)` - Remove all elements in the vector.
- `fn insert(self: & mut Self, index: usize, element: T)` - Insert `element` at position `index`.
- `fn try_insert(self: & mut Self, index: usize, element: T) -> Result<(), CapacityError<T>>` - Insert `element` at position `index`.
- `fn pop(self: & mut Self) -> Option<T>` - Remove the last element in the vector and return it.
- `fn swap_remove(self: & mut Self, index: usize) -> T` - Remove the element at `index` and swap the last element into its place.
- `fn swap_pop(self: & mut Self, index: usize) -> Option<T>` - Remove the element at `index` and swap the last element into its place.
- `fn remove(self: & mut Self, index: usize) -> T` - Remove the element at `index` and shift down the following elements.
- `fn pop_at(self: & mut Self, index: usize) -> Option<T>` - Remove the element at `index` and shift down the following elements.
- `fn retain<F>(self: & mut Self, f: F)` - Retains only the elements specified by the predicate.
- `fn spare_capacity_mut(self: & mut Self) -> & mut [MaybeUninit<T>]` - Returns the remaining spare capacity of the vector as a slice of
- `fn set_len(self: & mut Self, length: usize)` - Set the vector’s length without dropping or moving out elements
- `fn try_extend_from_slice(self: & mut Self, other: &[T]) -> Result<(), CapacityError>` - Copy all elements from the slice and append to the `ArrayVec`.
- `fn drain<R>(self: & mut Self, range: R) -> Drain<T, CAP>` - Create a draining iterator that removes the specified range in the vector
- `fn into_inner(self: Self) -> Result<[T; CAP], Self>` - Return the inner fixed size array, if it is full to its capacity.
- `fn into_inner_unchecked(self: Self) -> [T; CAP]` - Return the inner fixed size array.
- `fn take(self: & mut Self) -> Self` - Returns the ArrayVec, replacing the original with a new empty ArrayVec.
- `fn as_slice(self: &Self) -> &[T]` - Return a slice containing all elements of the vector.
- `fn as_mut_slice(self: & mut Self) -> & mut [T]` - Return a mutable slice containing all elements of the vector.
- `fn as_ptr(self: &Self) -> *const T` - Return a raw pointer to the vector's buffer.
- `fn as_mut_ptr(self: & mut Self) -> *mut T` - Return a raw mutable pointer to the vector's buffer.

**Traits:** Eq

**Trait Implementations:**

- **Borrow**
  - `fn borrow(self: &Self) -> &[T]`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<cmp::Ordering>`
  - `fn lt(self: &Self, other: &Self) -> bool`
  - `fn le(self: &Self, other: &Self) -> bool`
  - `fn ge(self: &Self, other: &Self) -> bool`
  - `fn gt(self: &Self, other: &Self) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, other: &[T]) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Default**
  - `fn default() -> ArrayVec<T, CAP>` - Return an empty array
- **TryFrom**
  - `fn try_from(slice: &[T]) -> Result<Self, <Self as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
  - `fn clone_from(self: & mut Self, rhs: &Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **From**
  - `fn from(array: [T; CAP]) -> Self`
- **FromIterator**
  - `fn from_iter<I>(iter: I) -> Self` - Create an `ArrayVec` from an iterator.
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut [T]`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Write**
  - `fn write(self: & mut Self, data: &[u8]) -> io::Result<usize>`
  - `fn flush(self: & mut Self) -> io::Result<()>`
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)` - Extend the `ArrayVec` with an iterator.
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[T]`
- **IntoIterator**
  - `fn into_iter(self: Self) -> IntoIter<T, CAP>`
- **BorrowMut**
  - `fn borrow_mut(self: & mut Self) -> & mut [T]`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> cmp::Ordering`
- **Drop**
  - `fn drop(self: & mut Self)`



## arrayvec::arrayvec::Drain

*Struct*

A draining iterator for `ArrayVec`.

**Generic Parameters:**
- 'a
- T
- const CAP

**Traits:** Send, Sync, ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Drop**
  - `fn drop(self: & mut Self)`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`



## arrayvec::arrayvec::IntoIter

*Struct*

By-value iterator for `ArrayVec`.

**Generic Parameters:**
- T
- const CAP

**Methods:**

- `fn as_slice(self: &Self) -> &[T]` - Returns the remaining items of this iterator as a slice.
- `fn as_mut_slice(self: & mut Self) -> & mut [T]` - Returns the remaining items of this iterator as a mutable slice.

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> IntoIter<T, CAP>`
- **Drop**
  - `fn drop(self: & mut Self)`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



