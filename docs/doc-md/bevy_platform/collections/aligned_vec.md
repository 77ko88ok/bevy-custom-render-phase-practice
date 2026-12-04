**bevy_platform > collections > aligned_vec**

# Module: collections::aligned_vec

## Contents

**Structs**

- [`AlignedVec`](#alignedvec) - A vector of bytes that dynamically aligns its memory to the specified alignment.

---

## bevy_platform::collections::aligned_vec::AlignedVec

*Struct*

A vector of bytes that dynamically aligns its memory to the specified alignment.

```
# use bevy_platform::collections::AlignedVec;
let bytes = AlignedVec::with_capacity(4096, 1);
assert_eq!(bytes.as_ptr().align_offset(4096), 0);
```

**Methods:**

- `fn alignment(self: &Self) -> usize` - The alignment of the vector
- `fn new(align: usize) -> Self` - Constructs a new, empty `AlignedVec`.
- `fn with_capacity(align: usize, capacity: usize) -> Self` - Constructs a new, empty `AlignedVec` with the specified alignment and capacity.
- `fn clear(self: & mut Self)` - Clears the vector, removing all values.
- `fn change_capacity(self: & mut Self, new_cap: usize)` - Change capacity of vector.
- `fn shrink_to_fit(self: & mut Self)` - Shrinks the capacity of the vector as much as possible.
- `fn as_mut_ptr(self: & mut Self) -> *mut u8` - Returns an unsafe mutable pointer to the vector's buffer.
- `fn as_mut_slice(self: & mut Self) -> & mut [u8]` - Extracts a mutable slice of the entire vector.
- `fn as_ptr(self: &Self) -> *const u8` - Returns a raw pointer to the vector's buffer.
- `fn as_slice(self: &Self) -> &[u8]` - Extracts a slice containing the entire vector.
- `fn capacity(self: &Self) -> usize` - Returns the number of elements the vector can hold without reallocating.
- `fn reserve(self: & mut Self, additional: usize)` - Reserves capacity for at least `additional` more bytes to be inserted
- `fn grow_capacity_to(self: & mut Self, new_cap: usize)` - Grows total capacity of vector to `new_cap` or more.
- `fn resize(self: & mut Self, new_len: usize, value: u8)` - Resizes the Vec in-place so that len is equal to `new_len`.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the vector contains no elements.
- `fn len(self: &Self) -> usize` - Returns the number of elements in the vector, also referred to as its
- `fn leak(self: Self) -> &'static  mut [u8]` - Consumes and leaks the `AlignedVec`, returning a mutable reference to
- `fn extend_from_slice(self: & mut Self, other: &[u8])` - Copies and appends all bytes in a slice to the `AlignedVec`.
- `fn pop(self: & mut Self) -> Option<u8>` - Removes the last element from a vector and returns it, or `None` if it
- `fn push(self: & mut Self, value: u8)` - Appends an element to the back of a collection.
- `fn reserve_exact(self: & mut Self, additional: usize)` - Reserves the minimum capacity for exactly `additional` more elements to
- `fn set_len(self: & mut Self, new_len: usize)` - Forces the length of the vector to `new_len`.
- `fn into_vec<T>(self: Self) -> Vec<T>` - Converts the vector into `Vec<T>`.
- `fn cast_slice<T>(self: &Self) -> &[T]` - Casts the vector to a slice of `T`.
- `fn cast_slice_mut<T>(self: & mut Self) -> & mut [T]` - Casts the vector to a mutable slice of `T`.
- `fn into_raw_parts(self: Self) -> (NonNull<u8>, usize, usize, usize)` - Decompose an [`AlignedVec`] into its raw components: `(NonNull pointer, align,
- `fn from_raw_parts(ptr: NonNull<u8>, align: usize, len: usize, cap: usize) -> Self` - Create an [`AlignedVec`] directly from a [`NonNull`] pointer, a length

**Traits:** Sync, Send

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **BorrowMut**
  - `fn borrow_mut(self: & mut Self) -> & mut [u8]`
- **Borrow**
  - `fn borrow(self: &Self) -> &[u8]`
- **From**
  - `fn from(value: Vec<T>) -> Self`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut [u8]`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[u8]`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: I) -> & mut <Self as >::Output`
- **Index**
  - `fn index(self: &Self, index: I) -> &<Self as >::Output`



