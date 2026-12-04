**tinyvec > slicevec > SliceVec**

# Module: slicevec::SliceVec

## Contents

**Functions**

- [`drain`](#drain) - Creates a draining iterator that removes the specified range in the vector
- [`resize_with`](#resize_with) - Resize the vec to the new length.

---

## tinyvec::slicevec::SliceVec::drain

*Function*

Creates a draining iterator that removes the specified range in the vector
and yields the removed items.

## Panics
* If the start is greater than the end
* If the end is past the edge of the vec.

## Example
```rust
# use tinyvec::*;
let mut arr = [6, 7, 8];
let mut sv = SliceVec::from(&mut arr);
let drained_values: ArrayVec<[i32; 4]> = sv.drain(1..).collect();
assert_eq!(sv.as_slice(), &[6][..]);
assert_eq!(drained_values.as_slice(), &[7, 8][..]);

sv.drain(..);
assert_eq!(sv.as_slice(), &[] as &[i32]);
```

```rust
fn drain<'p, R>(self: &'p  mut Self, range: R) -> SliceVecDrain<'p, 's, T>
```



## tinyvec::slicevec::SliceVec::resize_with

*Function*

Resize the vec to the new length.

* If it needs to be longer, it's filled with repeated calls to the
  provided function.
* If it needs to be shorter, it's truncated.
  * If the type needs to drop the truncated slots are filled with calls to
    the provided function.

## Example

```rust
# use tinyvec::*;
let mut arr = [1, 2, 3, 7, 7, 7, 7];
let mut sv = SliceVec::from_slice_len(&mut arr, 3);
sv.resize_with(5, Default::default);
assert_eq!(&sv[..], [1, 2, 3, 0, 0]);

let mut arr = [0, 0, 0, 0];
let mut sv = SliceVec::from_slice_len(&mut arr, 0);
let mut p = 1;
sv.resize_with(4, || {
  p *= 2;
  p
});
assert_eq!(&sv[..], [2, 4, 8, 16]);
```

```rust
fn resize_with<F>(self: & mut Self, new_len: usize, f: F)
```



