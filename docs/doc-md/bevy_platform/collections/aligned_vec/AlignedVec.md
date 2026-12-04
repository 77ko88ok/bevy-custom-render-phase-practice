**bevy_platform > collections > aligned_vec > AlignedVec**

# Module: collections::aligned_vec::AlignedVec

## Contents

**Functions**

- [`as_mut_ptr`](#as_mut_ptr) - Returns an unsafe mutable pointer to the vector's buffer.
- [`capacity`](#capacity) - Returns the number of elements the vector can hold without reallocating.
- [`from_raw_parts`](#from_raw_parts) - Create an [`AlignedVec`] directly from a [`NonNull`] pointer, a length
- [`len`](#len) - Returns the number of elements in the vector, also referred to as its

---

## bevy_platform::collections::aligned_vec::AlignedVec::as_mut_ptr

*Function*

Returns an unsafe mutable pointer to the vector's buffer.

The caller must ensure that the vector outlives the pointer this
function returns, or else it will end up pointing to garbage.
Modifying the vector may cause its buffer to be reallocated, which
would also make any pointers to it invalid.

# Examples
```
# use bevy_platform::collections::AlignedVec;
// Allocate 1-aligned vector big enough for 4 bytes.
let size = 4;
let mut x = AlignedVec::with_capacity(1, size);
let x_ptr = x.as_mut_ptr();

// Initialize elements via raw pointer writes, then set length.
unsafe {
    for i in 0..size {
        *x_ptr.add(i) = i as u8;
    }
    x.set_len(size);
}
assert_eq!(&*x, &[0, 1, 2, 3]);
```

```rust
fn as_mut_ptr(self: & mut Self) -> *mut u8
```



## bevy_platform::collections::aligned_vec::AlignedVec::capacity

*Function*

Returns the number of elements the vector can hold without reallocating.

# Examples
```
# use bevy_platform::collections::AlignedVec;
let vec = AlignedVec::with_capacity(16, 10);
assert_eq!(vec.capacity(), 10);
```

```rust
fn capacity(self: &Self) -> usize
```



## bevy_platform::collections::aligned_vec::AlignedVec::from_raw_parts

*Function*

Create an [`AlignedVec`] directly from a [`NonNull`] pointer, a length
and a capacity.

# Safety

This is highly unsafe, due to the number of invariants that aren't
checked:

* `align` must be a non-zero power of two, and must be less than
  `isize::MAX`.
* `capacity`, when rounded up to the nearest multiple of `align`, must
  not overflow `isize`.
* If the capacity is nonzero, `ptr` must have been allocated using
  the global allocator, such as via the [`alloc::alloc`] function,
  with a [`Layout`] using this exact `align` and a `size` of `capacity`.
  (Because similar to alignment, [`dealloc`] must be called with the
  same layout `size`.)
* If the capacity is zero, `ptr` need not point to allocated memory,
  but it must still be aligned to `align` bytes (i.e.
  `ptr.as_ptr() as usize % align == 0`).
* `length` needs to be less than or equal to `capacity`.

# Example

```
use bevy_platform::collections::AlignedVec;

let mut v: AlignedVec = AlignedVec::new(16);
for i in 1..=5 {
    v.push(i);
}

let (ptr, align, len, cap) = v.into_raw_parts();

let rebuilt: AlignedVec =
    unsafe { AlignedVec::from_raw_parts(ptr, align, len, cap) };
assert_eq!(rebuilt.as_slice(), &[1, 2, 3, 4, 5]);
```

```rust
fn from_raw_parts(ptr: NonNull<u8>, align: usize, len: usize, cap: usize) -> Self
```



## bevy_platform::collections::aligned_vec::AlignedVec::len

*Function*

Returns the number of elements in the vector, also referred to as its
'length'.

# Examples
```
# use bevy_platform::collections::AlignedVec;

let mut a = AlignedVec::new(16);
a.extend_from_slice(&[1, 2, 3]);
assert_eq!(a.len(), 3);
```

```rust
fn len(self: &Self) -> usize
```



