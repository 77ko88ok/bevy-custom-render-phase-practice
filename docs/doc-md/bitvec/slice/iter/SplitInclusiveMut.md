**bitvec > slice > iter > SplitInclusiveMut**

# Module: slice::iter::SplitInclusiveMut

## Contents

**Functions**

- [`remove_alias`](#remove_alias) - Removes a layer of `::Alias` tainting from the yielded item.

---

## bitvec::slice::iter::SplitInclusiveMut::remove_alias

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
fn remove_alias(self: Self) -> SplitInclusiveMutNoAlias<'a, T, O, P>
```



