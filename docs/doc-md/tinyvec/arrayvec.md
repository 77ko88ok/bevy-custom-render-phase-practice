**tinyvec > arrayvec**

# Module: arrayvec

## Contents

**Structs**

- [`ArrayVec`](#arrayvec) - An array-backed, vector-like data structure.
- [`ArrayVecIterator`](#arrayveciterator) - Iterator for consuming an `ArrayVec` and returning owned elements.
- [`ArrayVecSplice`](#arrayvecsplice) - Splicing iterator for `ArrayVec`
- [`TryFromSliceError`](#tryfromsliceerror) - The error type returned when a conversion from a slice to an [`ArrayVec`]

---

## tinyvec::arrayvec::ArrayVec

*Struct*

An array-backed, vector-like data structure.

* `ArrayVec` has a fixed capacity, equal to the minimum of the array size
  and `u16::MAX`. Note that not all capacities are necessarily supported by
  default. See comments in [`Array`].
* `ArrayVec` has a variable length, as you add and remove elements. Attempts
  to fill the vec beyond its capacity will cause a panic.
* All of the vec's array slots are always initialized in terms of Rust's
  memory model. When you remove an element from a location, the old value at
  that location is replaced with the type's default value.

The overall API of this type is intended to, as much as possible, emulate
the API of the [`Vec`](https://doc.rust-lang.org/alloc/vec/struct.Vec.html)
type.

## Construction

You can use the `array_vec!` macro similarly to how you might use the `vec!`
macro. Specify the array type, then optionally give all the initial values
you want to have.
```rust
# use tinyvec::*;
let some_ints = array_vec!([i32; 4] => 1, 2, 3);
assert_eq!(some_ints.len(), 3);
```

The [`default`](ArrayVec::new) for an `ArrayVec` is to have a default
array with length 0. The [`new`](ArrayVec::new) method is the same as
calling `default`
```rust
# use tinyvec::*;
let some_ints = ArrayVec::<[i32; 7]>::default();
assert_eq!(some_ints.len(), 0);

let more_ints = ArrayVec::<[i32; 7]>::new();
assert_eq!(some_ints, more_ints);
```

If you have an array and want the _whole thing_ to count as being "in" the
new `ArrayVec` you can use one of the `from` implementations. If you want
_part of_ the array then you can use
[`from_array_len`](ArrayVec::from_array_len):
```rust
# use tinyvec::*;
let some_ints = ArrayVec::from([5, 6, 7, 8]);
assert_eq!(some_ints.len(), 4);

let more_ints = ArrayVec::from_array_len([5, 6, 7, 8], 2);
assert_eq!(more_ints.len(), 2);

let no_ints: ArrayVec<[u8; 5]> = ArrayVec::from_array_empty([1, 2, 3, 4, 5]);
assert_eq!(no_ints.len(), 0);
```

**Generic Parameters:**
- A

**Methods:**

- `fn drain_to_vec_and_reserve(self: & mut Self, n: usize) -> Vec<<A as >::Item>` - Drains all elements to a Vec, but reserves additional space
- `fn drain_to_vec(self: & mut Self) -> Vec<<A as >::Item>` - Drains all elements to a Vec
- `fn as_inner(self: &Self) -> &A` - Returns the reference to the inner array of the `ArrayVec`.
- `fn from_array_empty(data: A) -> Self` - Wraps up an array as a new empty `ArrayVec`.
- `fn append(self: & mut Self, other: & mut Self)` - Move all values from `other` into this vec.
- `fn try_append<'other>(self: & mut Self, other: &'other  mut Self) -> Option<&'other  mut Self>` - Move all values from `other` into this vec.
- `fn as_mut_ptr(self: & mut Self) -> *mut <A as >::Item` - A `*mut` pointer to the backing array.
- `fn as_mut_slice(self: & mut Self) -> & mut [<A as >::Item]` - Performs a `deref_mut`, into unique slice form.
- `fn as_ptr(self: &Self) -> *const <A as >::Item` - A `*const` pointer to the backing array.
- `fn as_slice(self: &Self) -> &[<A as >::Item]` - Performs a `deref`, into shared slice form.
- `fn capacity(self: &Self) -> usize` - The capacity of the `ArrayVec`.
- `fn clear(self: & mut Self)` - Truncates the `ArrayVec` down to length 0.
- `fn drain<R>(self: & mut Self, range: R) -> ArrayVecDrain<<A as >::Item>` - Creates a draining iterator that removes the specified range in the vector
- `fn into_inner(self: Self) -> A` - Returns the inner array of the `ArrayVec`.
- `fn extend_from_slice(self: & mut Self, sli: &[<A as >::Item])` - Clone each element of the slice into this `ArrayVec`.
- `fn fill<I>(self: & mut Self, iter: I) -> <I as >::IntoIter` - Fill the vector until its capacity has been reached.
- `fn from_array_len(data: A, len: usize) -> Self` - Wraps up an array and uses the given length as the initial length.
- `fn insert(self: & mut Self, index: usize, item: <A as >::Item)` - Inserts an item at the position given, moving all following elements +1
- `fn try_insert(self: & mut Self, index: usize, item: <A as >::Item) -> Option<<A as >::Item>` - Tries to insert an item at the position given, moving all following
- `fn is_empty(self: &Self) -> bool` - Checks if the length is 0.
- `fn is_full(self: &Self) -> bool` - Checks if the length is equal to capacity.
- `fn len(self: &Self) -> usize` - The length of the `ArrayVec` (in elements).
- `fn new() -> Self` - Makes a new, empty `ArrayVec`.
- `fn pop(self: & mut Self) -> Option<<A as >::Item>` - Remove and return the last element of the vec, if there is one.
- `fn push(self: & mut Self, val: <A as >::Item)` - Place an element onto the end of the vec.
- `fn try_push(self: & mut Self, val: <A as >::Item) -> Option<<A as >::Item>` - Tries to place an element onto the end of the vec.\
- `fn remove(self: & mut Self, index: usize) -> <A as >::Item` - Removes the item at `index`, shifting all others down by one index.
- `fn resize(self: & mut Self, new_len: usize, new_val: <A as >::Item)` - As [`resize_with`](ArrayVec::resize_with)
- `fn resize_with<F>(self: & mut Self, new_len: usize, f: F)` - Resize the vec to the new length.
- `fn retain<F>(self: & mut Self, acceptable: F)` - Walk the vec and keep only the elements that pass the predicate given.
- `fn retain_mut<F>(self: & mut Self, acceptable: F)` - Retains only the elements specified by the predicate, passing a mutable
- `fn set_len(self: & mut Self, new_len: usize)` - Forces the length of the vector to `new_len`.
- `fn split_off(self: & mut Self, at: usize) -> Self` - Splits the collection at the point given.
- `fn splice<R, I>(self: & mut Self, range: R, replacement: I) -> ArrayVecSplice<A, core::iter::Fuse<<I as >::IntoIter>>` - Creates a splicing iterator that removes the specified range in the
- `fn swap_remove(self: & mut Self, index: usize) -> <A as >::Item` - Remove an element, swapping the end of the vec into its place.
- `fn truncate(self: & mut Self, new_len: usize)` - Reduces the vec's length to the given value.
- `fn try_from_array_len(data: A, len: usize) -> Result<Self, A>` - Wraps an array, using the given length as the starting length.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &&A) -> bool`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: I) -> & mut <Self as >::Output`
- **Index**
  - `fn index(self: &Self, index: I) -> &<Self as >::Output`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **Extend**
  - `fn extend<T>(self: & mut Self, iter: T)`
- **BorrowMut**
  - `fn borrow_mut(self: & mut Self) -> & mut [<A as >::Item]`
- **Borrow**
  - `fn borrow(self: &Self) -> &[<A as >::Item]`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **UpperExp**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut [<A as >::Item]`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **FromIterator**
  - `fn from_iter<T>(iter: T) -> Self`
- **TryFrom**
  - `fn try_from(slice: &[T]) -> Result<Self, <Self as >::Error>` - The output has a length equal to that of the slice, with the same capacity
- **LowerExp**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **From**
  - `fn from(data: A) -> Self` - The output has a length equal to the full array.
- **Default**
  - `fn default() -> Self`
- **Binary**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
  - `fn clone_from(self: & mut Self, o: &Self)`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[<A as >::Item]`
- **PartialEq**
  - `fn eq(self: &Self, other: &&[<A as >::Item]) -> bool`
- **Pointer**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`



## tinyvec::arrayvec::ArrayVecIterator

*Struct*

Iterator for consuming an `ArrayVec` and returning owned elements.

**Generic Parameters:**
- A

**Methods:**

- `fn as_slice(self: &Self) -> &[<A as >::Item]` - Returns the remaining items of this iterator as a slice.

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn nth(self: & mut Self, n: usize) -> Option<<A as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth_back(self: & mut Self, n: usize) -> Option<<Self as >::Item>`



## tinyvec::arrayvec::ArrayVecSplice

*Struct*

Splicing iterator for `ArrayVec`
See [`ArrayVec::splice`](ArrayVec::<A>::splice)

**Generic Parameters:**
- 'p
- A
- I

**Traits:** FusedIterator

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<A as >::Item>`
- **Drop**
  - `fn drop(self: & mut Self)`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<A as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## tinyvec::arrayvec::TryFromSliceError

*Struct*

The error type returned when a conversion from a slice to an [`ArrayVec`]
fails.

**Tuple Struct**: `()`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`



