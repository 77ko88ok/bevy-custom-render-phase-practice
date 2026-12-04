**bitvec > index > BitIdx**

# Module: index::BitIdx

## Contents

**Functions**

- [`range_all`](#range_all) - Iterates over all possible index values.
- [`select`](#select) - Computes the bit selector corresponding to `self` under an ordering.

---

## bitvec::index::BitIdx::range_all

*Function*

Iterates over all possible index values.

```rust
fn range_all() -> impl Trait
```



## bitvec::index::BitIdx::select

*Function*

Computes the bit selector corresponding to `self` under an ordering.

This forwards to [`O::select::<R>`], which is the only public, safe,
constructor for a bit selector.

[`O::select::<R>`]: crate::order::BitOrder::select

```rust
fn select<O>(self: Self) -> BitSel<R>
```



