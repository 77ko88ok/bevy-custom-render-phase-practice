**tinyvec > tinyvec > TinyVec**

# Module: tinyvec::TinyVec

## Contents

**Functions**

- [`splice`](#splice) - Creates a splicing iterator that removes the specified range in the

---

## tinyvec::tinyvec::TinyVec::splice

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

## Example
```rust
use tinyvec::*;
let mut tv = tiny_vec!([i32; 4] => 1, 2, 3);
let tv2: TinyVec<[i32; 4]> = tv.splice(1.., 4..=6).collect();
assert_eq!(tv.as_slice(), &[1, 4, 5, 6][..]);
assert_eq!(tv2.as_slice(), &[2, 3][..]);

tv.splice(.., None);
assert_eq!(tv.as_slice(), &[] as &[i32]);
```

```rust
fn splice<R, I>(self: & mut Self, range: R, replacement: I) -> TinyVecSplice<A, core::iter::Fuse<<I as >::IntoIter>>
```



