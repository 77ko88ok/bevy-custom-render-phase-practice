**read_fonts > tables > variations > TupleVariation**

# Module: tables::variations::TupleVariation

## Contents

**Functions**

- [`deltas`](#deltas) - Iterate over the deltas for this tuple.
- [`has_deltas_for_all_points`](#has_deltas_for_all_points) - Returns true if this tuple provides deltas for all points in a glyph.

---

## read_fonts::tables::variations::TupleVariation::deltas

*Function*

Iterate over the deltas for this tuple.

This does not account for scaling. Returns only explicitly encoded
deltas, e.g. an omission by IUP will not be present.

```rust
fn deltas(self: &Self) -> TupleDeltaIter<'a, T>
```



## read_fonts::tables::variations::TupleVariation::has_deltas_for_all_points

*Function*

Returns true if this tuple provides deltas for all points in a glyph.

```rust
fn has_deltas_for_all_points(self: &Self) -> bool
```



