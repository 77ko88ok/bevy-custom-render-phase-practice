**bitvec > slice > iter > Iter**

# Module: slice::iter::Iter

## Contents

**Functions**

- [`by_refs`](#by_refs) - Adapts the iterator to yield regular `&bool` references rather than the
- [`by_vals`](#by_vals) - Adapts the iterator to yield `bool` values rather than the

---

## bitvec::slice::iter::Iter::by_refs

*Function*

Adapts the iterator to yield regular `&bool` references rather than the
[proxy reference][0].

This allows the iterator to be used in APIs that expect ordinary
references. It reads from the proxy and provides an equivalent
`&'static bool`. The address value of the yielded reference is not
related to the addresses covered by the `BitSlice` buffer in any way.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![0, 1];
let mut iter = bits.iter().by_refs();
assert_eq!(iter.next(), Some(&false));
assert_eq!(iter.next(), Some(&true));
assert!(iter.next().is_none());
```

[0]: crate::ptr::BitRef

```rust
fn by_refs(self: Self) -> BitRefIter<'a, T, O>
```



## bitvec::slice::iter::Iter::by_vals

*Function*

Adapts the iterator to yield `bool` values rather than the
[proxy reference][0].

This allows the iterator to be used in APIs that expect direct values.
It dereferences the proxy and yields the referent `bool` directly. It
replaces `Iterator::copied`, which is not available on this type.

## Original

[`Iterator::copied`](core::iter::Iterator::copied)

## Performance

This bypasses the construction of a `BitRef` for each yielded bit. Do
not use `bits.as_bitptr_range().map(|bp| unsafe { bp.read() })` in a
misguided attempt to eke out some additional performance in your code.

This iterator is already the fastest possible walk across a bit-slice.
You do not need to beat it.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![0, 1];
let mut iter = bits.iter().by_vals();
assert_eq!(iter.next(), Some(false));
assert_eq!(iter.next(), Some(true));
assert!(iter.next().is_none());
```

[0]: crate::ptr::BitRef

```rust
fn by_vals(self: Self) -> BitValIter<'a, T, O>
```



