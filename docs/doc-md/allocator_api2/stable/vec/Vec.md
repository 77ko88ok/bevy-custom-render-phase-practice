**allocator_api2 > stable > vec > Vec**

# Module: stable::vec::Vec

## Contents

**Functions**

- [`append`](#append) - Moves all the elements of `other` into `self`, leaving `other` empty.
- [`as_mut_ptr`](#as_mut_ptr) - Returns an unsafe mutable pointer to the vector's buffer, or a dangling
- [`capacity`](#capacity) - Returns the total number of elements the vector can hold without
- [`clear`](#clear) - Clears the vector, removing all values.
- [`drain`](#drain) - Removes the specified range from the vector in bulk, returning all
- [`extend_from_slice`](#extend_from_slice) - Clones and appends all elements in a slice to the `Vec`.
- [`extend_from_within`](#extend_from_within) - Copies elements from `src` range to the end of the vector.
- [`from_raw_parts`](#from_raw_parts) - Creates a `Vec<T>` directly from a pointer, a capacity, and a length.
- [`from_raw_parts_in`](#from_raw_parts_in) - Creates a `Vec<T, A>` directly from a pointer, a capacity, a length,
- [`insert`](#insert) - Inserts an element at position `index` within the vector, shifting all
- [`len`](#len) - Returns the number of elements in the vector, also referred to
- [`new`](#new) - Constructs a new, empty `Vec<T>`.
- [`push`](#push) - Appends an element to the back of a collection.
- [`remove`](#remove) - Removes and returns the element at position `index` within the vector,
- [`reserve`](#reserve) - Reserves capacity for at least `additional` more elements to be inserted
- [`resize`](#resize) - Resizes the `Vec` in-place so that `len` is equal to `new_len`.
- [`resize_with`](#resize_with) - Resizes the `Vec` in-place so that `len` is equal to `new_len`.
- [`set_len`](#set_len) - Forces the length of the vector to `new_len`.
- [`shrink_to`](#shrink_to) - Shrinks the capacity of the vector with a lower bound.
- [`shrink_to_fit`](#shrink_to_fit) - Shrinks the capacity of the vector as much as possible.
- [`splice`](#splice) - Creates a splicing iterator that replaces the specified range in the vector
- [`swap_remove`](#swap_remove) - Removes an element from the vector and returns it.
- [`truncate`](#truncate) - Shortens the vector, keeping the first `len` elements and dropping
- [`try_reserve`](#try_reserve) - Tries to reserve capacity for at least `additional` more elements to be inserted
- [`with_capacity`](#with_capacity) - Constructs a new, empty `Vec<T>` with at least the specified capacity.

---

## allocator_api2::stable::vec::Vec::append

*Function*

Moves all the elements of `other` into `self`, leaving `other` empty.

# Panics

Panics if the new capacity exceeds `isize::MAX` bytes.

# Examples

```
let mut vec = vec![1, 2, 3];
let mut vec2 = vec![4, 5, 6];
vec.append(&mut vec2);
assert_eq!(vec, [1, 2, 3, 4, 5, 6]);
assert_eq!(vec2, []);
```

```rust
fn append(self: & mut Self, other: & mut Self)
```



## allocator_api2::stable::vec::Vec::as_mut_ptr

*Function*

Returns an unsafe mutable pointer to the vector's buffer, or a dangling
raw pointer valid for zero sized reads if the vector didn't allocate.

The caller must ensure that the vector outlives the pointer this
function returns, or else it will end up pointing to garbage.
Modifying the vector may cause its buffer to be reallocated,
which would also make any pointers to it invalid.

# Examples

```
// Allocate vector big enough for 4 elements.
let size = 4;
let mut x: Vec<i32> = Vec::with_capacity(size);
let x_ptr = x.as_mut_ptr();

// Initialize elements via raw pointer writes, then set length.
unsafe {
    for i in 0..size {
        *x_ptr.add(i) = i as i32;
    }
    x.set_len(size);
}
assert_eq!(&*x, &[0, 1, 2, 3]);
```

```rust
fn as_mut_ptr(self: & mut Self) -> *mut T
```



## allocator_api2::stable::vec::Vec::capacity

*Function*

Returns the total number of elements the vector can hold without
reallocating.

# Examples

```
let mut vec: Vec<i32> = Vec::with_capacity(10);
vec.push(42);
assert_eq!(vec.capacity(), 10);
```

```rust
fn capacity(self: &Self) -> usize
```



## allocator_api2::stable::vec::Vec::clear

*Function*

Clears the vector, removing all values.

Note that this method has no effect on the allocated capacity
of the vector.

# Examples

```
let mut v = vec![1, 2, 3];

v.clear();

assert!(v.is_empty());
```

```rust
fn clear(self: & mut Self)
```



## allocator_api2::stable::vec::Vec::drain

*Function*

Removes the specified range from the vector in bulk, returning all
removed elements as an iterator. If the iterator is dropped before
being fully consumed, it drops the remaining removed elements.

The returned iterator keeps a mutable borrow on the vector to optimize
its implementation.

# Panics

Panics if the starting point is greater than the end point or if
the end point is greater than the length of the vector.

# Leaking

If the returned iterator goes out of scope without being dropped (due to
[`mem::forget`], for example), the vector may have lost and leaked
elements arbitrarily, including elements outside the range.

# Examples

```
let mut v = vec![1, 2, 3];
let u: Vec<_> = v.drain(1..).collect();
assert_eq!(v, &[1]);
assert_eq!(u, &[2, 3]);

// A full range clears the vector, like `clear()` does
v.drain(..);
assert_eq!(v, &[]);
```

```rust
fn drain<R>(self: & mut Self, range: R) -> Drain<T, A>
```



## allocator_api2::stable::vec::Vec::extend_from_slice

*Function*

Clones and appends all elements in a slice to the `Vec`.

Iterates over the slice `other`, clones each element, and then appends
it to this `Vec`. The `other` slice is traversed in-order.

Note that this function is same as [`extend`] except that it is
specialized to work with slices instead. If and when Rust gets
specialization this function will likely be deprecated (but still
available).

# Examples

```
let mut vec = vec![1];
vec.extend_from_slice(&[2, 3, 4]);
assert_eq!(vec, [1, 2, 3, 4]);
```

[`extend`]: Vec::extend

```rust
fn extend_from_slice(self: & mut Self, other: &[T])
```



## allocator_api2::stable::vec::Vec::extend_from_within

*Function*

Copies elements from `src` range to the end of the vector.

# Panics

Panics if the starting point is greater than the end point or if
the end point is greater than the length of the vector.

# Examples

```
let mut vec = vec![0, 1, 2, 3, 4];

vec.extend_from_within(2..);
assert_eq!(vec, [0, 1, 2, 3, 4, 2, 3, 4]);

vec.extend_from_within(..2);
assert_eq!(vec, [0, 1, 2, 3, 4, 2, 3, 4, 0, 1]);

vec.extend_from_within(4..8);
assert_eq!(vec, [0, 1, 2, 3, 4, 2, 3, 4, 0, 1, 4, 2, 3, 4]);
```

```rust
fn extend_from_within<R>(self: & mut Self, src: R)
```



## allocator_api2::stable::vec::Vec::from_raw_parts

*Function*

Creates a `Vec<T>` directly from a pointer, a capacity, and a length.

# Safety

This is highly unsafe, due to the number of invariants that aren't
checked:

* `T` needs to have the same alignment as what `ptr` was allocated with.
  (`T` having a less strict alignment is not sufficient, the alignment really
  needs to be equal to satisfy the [`dealloc`] requirement that memory must be
  allocated and deallocated with the same layout.)
* The size of `T` times the `capacity` (ie. the allocated size in bytes) needs
  to be the same size as the pointer was allocated with. (Because similar to
  alignment, [`dealloc`] must be called with the same layout `size`.)
* `length` needs to be less than or equal to `capacity`.
* The first `length` values must be properly initialized values of type `T`.
* `capacity` needs to be the capacity that the pointer was allocated with.
* The allocated size in bytes must be no larger than `isize::MAX`.
  See the safety documentation of [`pointer::offset`](https://doc.rust-lang.org/nightly/std/primitive.pointer.html#method.offset).

These requirements are always upheld by any `ptr` that has been allocated
via `Vec<T>`. Other allocation sources are allowed if the invariants are
upheld.

Violating these may cause problems like corrupting the allocator's
internal data structures. For example it is normally **not** safe
to build a `Vec<u8>` from a pointer to a C `char` array with length
`size_t`, doing so is only safe if the array was initially allocated by
a `Vec` or `String`.
It's also not safe to build one from a `Vec<u16>` and its length, because
the allocator cares about the alignment, and these two types have different
alignments. The buffer was allocated with alignment 2 (for `u16`), but after
turning it into a `Vec<u8>` it'll be deallocated with alignment 1. To avoid
these issues, it is often preferable to do casting/transmuting using
[`slice::from_raw_parts`] instead.

The ownership of `ptr` is effectively transferred to the
`Vec<T>` which may then deallocate, reallocate or change the
contents of memory pointed to by the pointer at will. Ensure
that nothing else uses the pointer after calling this
function.

[`String`]: alloc_crate::string::String
[`dealloc`]: crate::alloc::GlobalAlloc::dealloc

# Examples

```
use std::ptr;
use std::mem;

let v = vec![1, 2, 3];

// Prevent running `v`'s destructor so we are in complete control
// of the allocation.
let mut v = mem::ManuallyDrop::new(v);

// Pull out the various important pieces of information about `v`
let p = v.as_mut_ptr();
let len = v.len();
let cap = v.capacity();

unsafe {
    // Overwrite memory with 4, 5, 6
    for i in 0..len {
        ptr::write(p.add(i), 4 + i);
    }

    // Put everything back together into a Vec
    let rebuilt = Vec::from_raw_parts(p, len, cap);
    assert_eq!(rebuilt, [4, 5, 6]);
}
```

Using memory that was allocated elsewhere:

```rust
#![feature(allocator_api)]

use std::alloc::{AllocError, Allocator, Global, Layout};

fn main() {
    let layout = Layout::array::<u32>(16).expect("overflow cannot happen");

    let vec = unsafe {
        let mem = match Global.allocate(layout) {
            Ok(mem) => mem.cast::<u32>().as_ptr(),
            Err(AllocError) => return,
        };

        mem.write(1_000_000);

        Vec::from_raw_parts_in(mem, 1, 16, Global)
    };

    assert_eq!(vec, &[1_000_000]);
    assert_eq!(vec.capacity(), 16);
}
```

```rust
fn from_raw_parts(ptr: *mut T, length: usize, capacity: usize) -> Self
```



## allocator_api2::stable::vec::Vec::from_raw_parts_in

*Function*

Creates a `Vec<T, A>` directly from a pointer, a capacity, a length,
and an allocator.

# Safety

This is highly unsafe, due to the number of invariants that aren't
checked:

* `T` needs to have the same alignment as what `ptr` was allocated with.
  (`T` having a less strict alignment is not sufficient, the alignment really
  needs to be equal to satisfy the [`dealloc`] requirement that memory must be
  allocated and deallocated with the same layout.)
* The size of `T` times the `capacity` (ie. the allocated size in bytes) needs
  to be the same size as the pointer was allocated with. (Because similar to
  alignment, [`dealloc`] must be called with the same layout `size`.)
* `length` needs to be less than or equal to `capacity`.
* The first `length` values must be properly initialized values of type `T`.
* `capacity` needs to [*fit*] the layout size that the pointer was allocated with.
* The allocated size in bytes must be no larger than `isize::MAX`.
  See the safety documentation of [`pointer::offset`](https://doc.rust-lang.org/nightly/std/primitive.pointer.html#method.offset).

These requirements are always upheld by any `ptr` that has been allocated
via `Vec<T, A>`. Other allocation sources are allowed if the invariants are
upheld.

Violating these may cause problems like corrupting the allocator's
internal data structures. For example it is **not** safe
to build a `Vec<u8>` from a pointer to a C `char` array with length `size_t`.
It's also not safe to build one from a `Vec<u16>` and its length, because
the allocator cares about the alignment, and these two types have different
alignments. The buffer was allocated with alignment 2 (for `u16`), but after
turning it into a `Vec<u8>` it'll be deallocated with alignment 1.

The ownership of `ptr` is effectively transferred to the
`Vec<T>` which may then deallocate, reallocate or change the
contents of memory pointed to by the pointer at will. Ensure
that nothing else uses the pointer after calling this
function.

[`String`]: alloc_crate::string::String
[`dealloc`]: crate::alloc::GlobalAlloc::dealloc
[*fit*]: crate::alloc::Allocator#memory-fitting

# Examples

```
use std::alloc::System;

use std::ptr;
use std::mem;


# use allocator_api2::vec::Vec;
let mut v = Vec::with_capacity_in(3, System);
v.push(1);
v.push(2);
v.push(3);

// Prevent running `v`'s destructor so we are in complete control
// of the allocation.
let mut v = mem::ManuallyDrop::new(v);

// Pull out the various important pieces of information about `v`
let p = v.as_mut_ptr();
let len = v.len();
let cap = v.capacity();
let alloc = v.allocator();

unsafe {
    // Overwrite memory with 4, 5, 6
    for i in 0..len {
        ptr::write(p.add(i), 4 + i);
    }

    // Put everything back together into a Vec
    let rebuilt = Vec::from_raw_parts_in(p, len, cap, alloc.clone());
    assert_eq!(rebuilt, [4, 5, 6]);
}
```

Using memory that was allocated elsewhere:

```rust
use std::alloc::{alloc, Layout};

fn main() {
    let layout = Layout::array::<u32>(16).expect("overflow cannot happen");
    let vec = unsafe {
        let mem = alloc(layout).cast::<u32>();
        if mem.is_null() {
            return;
        }

        mem.write(1_000_000);

        Vec::from_raw_parts(mem, 1, 16)
    };

    assert_eq!(vec, &[1_000_000]);
    assert_eq!(vec.capacity(), 16);
}
```

```rust
fn from_raw_parts_in(ptr: *mut T, length: usize, capacity: usize, alloc: A) -> Self
```



## allocator_api2::stable::vec::Vec::insert

*Function*

Inserts an element at position `index` within the vector, shifting all
elements after it to the right.

# Panics

Panics if `index > len`.

# Examples

```
let mut vec = vec![1, 2, 3];
vec.insert(1, 4);
assert_eq!(vec, [1, 4, 2, 3]);
vec.insert(4, 5);
assert_eq!(vec, [1, 4, 2, 3, 5]);
```

```rust
fn insert(self: & mut Self, index: usize, element: T)
```



## allocator_api2::stable::vec::Vec::len

*Function*

Returns the number of elements in the vector, also referred to
as its 'length'.

# Examples

```
let a = vec![1, 2, 3];
assert_eq!(a.len(), 3);
```

```rust
fn len(self: &Self) -> usize
```



## allocator_api2::stable::vec::Vec::new

*Function*

Constructs a new, empty `Vec<T>`.

The vector will not allocate until elements are pushed onto it.

# Examples

```
# #![allow(unused_mut)]
let mut vec: Vec<i32> = Vec::new();
```

```rust
fn new() -> Self
```



## allocator_api2::stable::vec::Vec::push

*Function*

Appends an element to the back of a collection.

# Panics

Panics if the new capacity exceeds `isize::MAX` bytes.

# Examples

```
let mut vec = vec![1, 2];
vec.push(3);
assert_eq!(vec, [1, 2, 3]);
```

```rust
fn push(self: & mut Self, value: T)
```



## allocator_api2::stable::vec::Vec::remove

*Function*

Removes and returns the element at position `index` within the vector,
shifting all elements after it to the left.

Note: Because this shifts over the remaining elements, it has a
worst-case performance of *O*(*n*). If you don't need the order of elements
to be preserved, use [`swap_remove`] instead. If you'd like to remove
elements from the beginning of the `Vec`, consider using
[`VecDeque::pop_front`] instead.

[`swap_remove`]: Vec::swap_remove
[`VecDeque::pop_front`]: alloc_crate::collections::VecDeque::pop_front

# Panics

Panics if `index` is out of bounds.

# Examples

```
let mut v = vec![1, 2, 3];
assert_eq!(v.remove(1), 2);
assert_eq!(v, [1, 3]);
```

```rust
fn remove(self: & mut Self, index: usize) -> T
```



## allocator_api2::stable::vec::Vec::reserve

*Function*

Reserves capacity for at least `additional` more elements to be inserted
in the given `Vec<T>`. The collection may reserve more space to
speculatively avoid frequent reallocations. After calling `reserve`,
capacity will be greater than or equal to `self.len() + additional`.
Does nothing if capacity is already sufficient.

# Panics

Panics if the new capacity exceeds `isize::MAX` bytes.

# Examples

```
let mut vec = vec![1];
vec.reserve(10);
assert!(vec.capacity() >= 11);
```

```rust
fn reserve(self: & mut Self, additional: usize)
```



## allocator_api2::stable::vec::Vec::resize

*Function*

Resizes the `Vec` in-place so that `len` is equal to `new_len`.

If `new_len` is greater than `len`, the `Vec` is extended by the
difference, with each additional slot filled with `value`.
If `new_len` is less than `len`, the `Vec` is simply truncated.

This method requires `T` to implement [`Clone`],
in order to be able to clone the passed value.
If you need more flexibility (or want to rely on [`Default`] instead of
[`Clone`]), use [`Vec::resize_with`].
If you only need to resize to a smaller size, use [`Vec::truncate`].

# Examples

```
let mut vec = vec!["hello"];
vec.resize(3, "world");
assert_eq!(vec, ["hello", "world", "world"]);

let mut vec = vec![1, 2, 3, 4];
vec.resize(2, 0);
assert_eq!(vec, [1, 2]);
```

```rust
fn resize(self: & mut Self, new_len: usize, value: T)
```



## allocator_api2::stable::vec::Vec::resize_with

*Function*

Resizes the `Vec` in-place so that `len` is equal to `new_len`.

If `new_len` is greater than `len`, the `Vec` is extended by the
difference, with each additional slot filled with the result of
calling the closure `f`. The return values from `f` will end up
in the `Vec` in the order they have been generated.

If `new_len` is less than `len`, the `Vec` is simply truncated.

This method uses a closure to create new values on every push. If
you'd rather [`Clone`] a given value, use [`Vec::resize`]. If you
want to use the [`Default`] trait to generate values, you can
pass [`Default::default`] as the second argument.

# Examples

```
let mut vec = vec![1, 2, 3];
vec.resize_with(5, Default::default);
assert_eq!(vec, [1, 2, 3, 0, 0]);

let mut vec = vec![];
let mut p = 1;
vec.resize_with(4, || { p *= 2; p });
assert_eq!(vec, [2, 4, 8, 16]);
```

```rust
fn resize_with<F>(self: & mut Self, new_len: usize, f: F)
```



## allocator_api2::stable::vec::Vec::set_len

*Function*

Forces the length of the vector to `new_len`.

This is a low-level operation that maintains none of the normal
invariants of the type. Normally changing the length of a vector
is done using one of the safe operations instead, such as
[`truncate`], [`resize`], [`extend`], or [`clear`].

[`truncate`]: Vec::truncate
[`resize`]: Vec::resize
[`extend`]: Extend::extend
[`clear`]: Vec::clear

# Safety

- `new_len` must be less than or equal to [`capacity()`].
- The elements at `old_len..new_len` must be initialized.

[`capacity()`]: Vec::capacity

# Examples

This method can be useful for situations in which the vector
is serving as a buffer for other code, particularly over FFI:

```no_run
# #![allow(dead_code)]
# // This is just a minimal skeleton for the doc example;
# // don't use this as a starting point for a real library.
# pub struct StreamWrapper { strm: *mut std::ffi::c_void }
# const Z_OK: i32 = 0;
# extern "C" {
#     fn deflateGetDictionary(
#         strm: *mut std::ffi::c_void,
#         dictionary: *mut u8,
#         dictLength: *mut usize,
#     ) -> i32;
# }
# impl StreamWrapper {
pub fn get_dictionary(&self) -> Option<Vec<u8>> {
    // Per the FFI method's docs, "32768 bytes is always enough".
    let mut dict = Vec::with_capacity(32_768);
    let mut dict_length = 0;
    // SAFETY: When `deflateGetDictionary` returns `Z_OK`, it holds that:
    // 1. `dict_length` elements were initialized.
    // 2. `dict_length` <= the capacity (32_768)
    // which makes `set_len` safe to call.
    unsafe {
        // Make the FFI call...
        let r = deflateGetDictionary(self.strm, dict.as_mut_ptr(), &mut dict_length);
        if r == Z_OK {
            // ...and update the length to what was initialized.
            dict.set_len(dict_length);
            Some(dict)
        } else {
            None
        }
    }
}
# }
```

While the following example is sound, there is a memory leak since
the inner vectors were not freed prior to the `set_len` call:

```
let mut vec = vec![vec![1, 0, 0],
                   vec![0, 1, 0],
                   vec![0, 0, 1]];
// SAFETY:
// 1. `old_len..0` is empty so no elements need to be initialized.
// 2. `0 <= capacity` always holds whatever `capacity` is.
unsafe {
    vec.set_len(0);
}
```

Normally, here, one would use [`clear`] instead to correctly drop
the contents and thus not leak memory.

```rust
fn set_len(self: & mut Self, new_len: usize)
```



## allocator_api2::stable::vec::Vec::shrink_to

*Function*

Shrinks the capacity of the vector with a lower bound.

The capacity will remain at least as large as both the length
and the supplied value.

If the current capacity is less than the lower limit, this is a no-op.

# Examples

```
let mut vec = Vec::with_capacity(10);
vec.extend([1, 2, 3]);
assert_eq!(vec.capacity(), 10);
vec.shrink_to(4);
assert!(vec.capacity() >= 4);
vec.shrink_to(0);
assert!(vec.capacity() >= 3);
```

```rust
fn shrink_to(self: & mut Self, min_capacity: usize)
```



## allocator_api2::stable::vec::Vec::shrink_to_fit

*Function*

Shrinks the capacity of the vector as much as possible.

It will drop down as close as possible to the length but the allocator
may still inform the vector that there is space for a few more elements.

# Examples

```
let mut vec = Vec::with_capacity(10);
vec.extend([1, 2, 3]);
assert_eq!(vec.capacity(), 10);
vec.shrink_to_fit();
assert!(vec.capacity() >= 3);
```

```rust
fn shrink_to_fit(self: & mut Self)
```



## allocator_api2::stable::vec::Vec::splice

*Function*

Creates a splicing iterator that replaces the specified range in the vector
with the given `replace_with` iterator and yields the removed items.
`replace_with` does not need to be the same length as `range`.

`range` is removed even if the iterator is not consumed until the end.

It is unspecified how many elements are removed from the vector
if the `Splice` value is leaked.

The input iterator `replace_with` is only consumed when the `Splice` value is dropped.

This is optimal if:

* The tail (elements in the vector after `range`) is empty,
* or `replace_with` yields fewer or equal elements than `range`’s length
* or the lower bound of its `size_hint()` is exact.

Otherwise, a temporary vector is allocated and the tail is moved twice.

# Panics

Panics if the starting point is greater than the end point or if
the end point is greater than the length of the vector.

# Examples

```
let mut v = vec![1, 2, 3, 4];
let new = [7, 8, 9];
let u: Vec<_> = v.splice(1..3, new).collect();
assert_eq!(v, &[1, 7, 8, 9, 4]);
assert_eq!(u, &[2, 3]);
```

```rust
fn splice<R, I>(self: & mut Self, range: R, replace_with: I) -> Splice<<I as >::IntoIter, A>
```



## allocator_api2::stable::vec::Vec::swap_remove

*Function*

Removes an element from the vector and returns it.

The removed element is replaced by the last element of the vector.

This does not preserve ordering, but is *O*(1).
If you need to preserve the element order, use [`remove`] instead.

[`remove`]: Vec::remove

# Panics

Panics if `index` is out of bounds.

# Examples

```
let mut v = vec!["foo", "bar", "baz", "qux"];

assert_eq!(v.swap_remove(1), "bar");
assert_eq!(v, ["foo", "qux", "baz"]);

assert_eq!(v.swap_remove(0), "foo");
assert_eq!(v, ["baz", "qux"]);
```

```rust
fn swap_remove(self: & mut Self, index: usize) -> T
```



## allocator_api2::stable::vec::Vec::truncate

*Function*

Shortens the vector, keeping the first `len` elements and dropping
the rest.

If `len` is greater than the vector's current length, this has no
effect.

The [`drain`] method can emulate `truncate`, but causes the excess
elements to be returned instead of dropped.

Note that this method has no effect on the allocated capacity
of the vector.

# Examples

Truncating a five element vector to two elements:

```
let mut vec = vec![1, 2, 3, 4, 5];
vec.truncate(2);
assert_eq!(vec, [1, 2]);
```

No truncation occurs when `len` is greater than the vector's current
length:

```
let mut vec = vec![1, 2, 3];
vec.truncate(8);
assert_eq!(vec, [1, 2, 3]);
```

Truncating when `len == 0` is equivalent to calling the [`clear`]
method.

```
let mut vec = vec![1, 2, 3];
vec.truncate(0);
assert_eq!(vec, []);
```

[`clear`]: Vec::clear
[`drain`]: Vec::drain

```rust
fn truncate(self: & mut Self, len: usize)
```



## allocator_api2::stable::vec::Vec::try_reserve

*Function*

Tries to reserve capacity for at least `additional` more elements to be inserted
in the given `Vec<T>`. The collection may reserve more space to speculatively avoid
frequent reallocations. After calling `try_reserve`, capacity will be
greater than or equal to `self.len() + additional` if it returns
`Ok(())`. Does nothing if capacity is already sufficient. This method
preserves the contents even if an error occurs.

# Errors

If the capacity overflows, or the allocator reports a failure, then an error
is returned.

# Examples

```
use allocator_api2::collections::TryReserveError;

fn process_data(data: &[u32]) -> Result<Vec<u32>, TryReserveError> {
    let mut output = Vec::new();

    // Pre-reserve the memory, exiting if we can't
    output.try_reserve(data.len())?;

    // Now we know this can't OOM in the middle of our complex work
    output.extend(data.iter().map(|&val| {
        val * 2 + 5 // very complicated
    }));

    Ok(output)
}
# process_data(&[1, 2, 3]).expect("why is the test harness OOMing on 12 bytes?");
```

```rust
fn try_reserve(self: & mut Self, additional: usize) -> Result<(), TryReserveError>
```



## allocator_api2::stable::vec::Vec::with_capacity

*Function*

Constructs a new, empty `Vec<T>` with at least the specified capacity.

The vector will be able to hold at least `capacity` elements without
reallocating. This method is allowed to allocate for more elements than
`capacity`. If `capacity` is 0, the vector will not allocate.

It is important to note that although the returned vector has the
minimum *capacity* specified, the vector will have a zero *length*. For
an explanation of the difference between length and capacity, see
*[Capacity and reallocation]*.

If it is important to know the exact allocated capacity of a `Vec`,
always use the [`capacity`] method after construction.

For `Vec<T>` where `T` is a zero-sized type, there will be no allocation
and the capacity will always be `usize::MAX`.

[Capacity and reallocation]: #capacity-and-reallocation
[`capacity`]: Vec::capacity

# Panics

Panics if the new capacity exceeds `isize::MAX` bytes.

# Examples

```
let mut vec = Vec::with_capacity(10);

// The vector contains no items, even though it has capacity for more
assert_eq!(vec.len(), 0);
assert!(vec.capacity() >= 10);

// These are all done without reallocating...
for i in 0..10 {
    vec.push(i);
}
assert_eq!(vec.len(), 10);
assert!(vec.capacity() >= 10);

// ...but this may make the vector reallocate
vec.push(11);
assert_eq!(vec.len(), 11);
assert!(vec.capacity() >= 11);

// A vector of a zero-sized type will always over-allocate, since no
// allocation is necessary
let vec_units = Vec::<()>::with_capacity(10);
assert_eq!(vec_units.capacity(), usize::MAX);
```

```rust
fn with_capacity(capacity: usize) -> Self
```



