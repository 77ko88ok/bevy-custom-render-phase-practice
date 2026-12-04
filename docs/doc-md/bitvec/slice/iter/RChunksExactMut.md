**bitvec > slice > iter > RChunksExactMut**

# Module: slice::iter::RChunksExactMut

## Contents

**Functions**

- [`into_remainder`](#into_remainder) - Consumes the iterator, returning the remnant bit-slice that it will not
- [`remove_alias`](#remove_alias) - Removes a layer of `::Alias` tainting from the yielded item.
- [`take_remainder`](#take_remainder) - Takes the remnant bit-slice out of the iterator.

---

## bitvec::slice::iter::RChunksExactMut::into_remainder

*Function*

Consumes the iterator, returning the remnant bit-slice that it will not
yield.

## Original

[`RChunksExactMut::into_remainder`][0]

[0]: core::slice::RChunksExactMut::into_remainder

```rust
fn into_remainder(self: Self) -> &'a  mut BitSlice<<T as >::Alias, O>
```



## bitvec::slice::iter::RChunksExactMut::remove_alias

*Function*

Removes a layer of `::Alias` tainting from the yielded item.

## Safety

You *must* consume the adapted iterator in a loop that does not
allow multiple yielded items to exist in the same scope. Each
yielded item must have a completely non-overlapping lifetime
from all the others.

The items yielded by this iterator will not have an additional
alias marker applied to them, so their use in an iteration
sequence will not be penalized when the surrounding code ensures
that each item yielded by the iterator is destroyed before the
next is produced.

This adapter does **not** convert the iterator to use the
[`T::Mem`] raw underlying type, as it can be applied to an
iterator over an already-aliased bit-slice and must preserve the
initial condition. Its *only* effect is to remove the additional
[`T::Alias`] marker imposed by the mutable iterators.

Violating this requirement causes memory-unsafety and breaks
Rust’s data-race guarantees.

[`T::Alias`]: crate::store::BitStore::Alias
[`T::Mem`]: crate::store::BitStore::Mem

```rust
fn remove_alias(self: Self) -> RChunksExactMutNoAlias<'a, T, O>
```



## bitvec::slice::iter::RChunksExactMut::take_remainder

*Function*

Takes the remnant bit-slice out of the iterator.

The first time this is called, it will produce the remnant; on each
subsequent call, it will produce an empty bit-slice.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![mut 0; 5];
let mut chunks = bits.rchunks_exact_mut(3);

assert_eq!(chunks.take_remainder(), bits![0; 2]);
assert!(chunks.take_remainder().is_empty());
```

```rust
fn take_remainder(self: & mut Self) -> &'a  mut BitSlice<<T as >::Alias, O>
```



