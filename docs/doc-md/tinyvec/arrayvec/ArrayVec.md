**tinyvec > arrayvec > ArrayVec**

# Module: arrayvec::ArrayVec

## Contents

**Functions**

- [`drain`](#drain) - Creates a draining iterator that removes the specified range in the vector
- [`from_array_len`](#from_array_len) - Wraps up an array and uses the given length as the initial length.
- [`new`](#new) - Makes a new, empty `ArrayVec`.
- [`resize_with`](#resize_with) - Resize the vec to the new length.
- [`splice`](#splice) - Creates a splicing iterator that removes the specified range in the

---

## tinyvec::arrayvec::ArrayVec::drain

*Function*

Creates a draining iterator that removes the specified range in the vector
and yields the removed items.

## Panics
* If the start is greater than the end
* If the end is past the edge of the vec.

## Example
```rust
# use tinyvec::*;
let mut av = array_vec!([i32; 4] => 1, 2, 3);
let av2: ArrayVec<[i32; 4]> = av.drain(1..).collect();
assert_eq!(av.as_slice(), &[1][..]);
assert_eq!(av2.as_slice(), &[2, 3][..]);

av.drain(..);
assert_eq!(av.as_slice(), &[] as &[i32]);
```

```rust
fn drain<R>(self: & mut Self, range: R) -> ArrayVecDrain<<A as >::Item>
```



## tinyvec::arrayvec::ArrayVec::from_array_len

*Function*

Wraps up an array and uses the given length as the initial length.

If you want to simply use the full array, use `from` instead.

## Panics

* The length specified must be less than or equal to the capacity of the
  array.

```rust
fn from_array_len(data: A, len: usize) -> Self
```



## tinyvec::arrayvec::ArrayVec::new

*Function*

Makes a new, empty `ArrayVec`.

```rust
fn new() -> Self
```



## tinyvec::arrayvec::ArrayVec::resize_with

*Function*

Resize the vec to the new length.

If it needs to be longer, it's filled with repeated calls to the provided
function. If it needs to be shorter, it's truncated.

## Example

```rust
# use tinyvec::*;

let mut av = array_vec!([i32; 10] => 1, 2, 3);
av.resize_with(5, Default::default);
assert_eq!(&av[..], [1, 2, 3, 0, 0]);

let mut av = array_vec!([i32; 10]);
let mut p = 1;
av.resize_with(4, || {
  p *= 2;
  p
});
assert_eq!(&av[..], [2, 4, 8, 16]);
```

```rust
fn resize_with<F>(self: & mut Self, new_len: usize, f: F)
```



## tinyvec::arrayvec::ArrayVec::splice

*Function*

Creates a splicing iterator that removes the specified range in the
vector, yields the removed items, and replaces them with elements from
the provided iterator.

`splice` fuses the provided iterator, so elements after the first `None`
are ignored.

## Panics
* If the start is greater than the end.
* If the end is past the edge of the vec.
* If the provided iterator panics.
* If the new length would overflow the capacity of the array. Because
  `ArrayVecSplice` adds elements to this vec in its destructor when
  necessary, this panic would occur when it is dropped.

## Example
```rust
use tinyvec::*;
let mut av = array_vec!([i32; 4] => 1, 2, 3);
let av2: ArrayVec<[i32; 4]> = av.splice(1.., 4..=6).collect();
assert_eq!(av.as_slice(), &[1, 4, 5, 6][..]);
assert_eq!(av2.as_slice(), &[2, 3][..]);

av.splice(.., None);
assert_eq!(av.as_slice(), &[] as &[i32]);
```

```rust
fn splice<R, I>(self: & mut Self, range: R, replacement: I) -> ArrayVecSplice<A, core::iter::Fuse<<I as >::IntoIter>>
```



