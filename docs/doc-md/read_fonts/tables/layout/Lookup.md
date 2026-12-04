**read_fonts > tables > layout > Lookup**

# Module: tables::layout::Lookup

## Contents

**Functions**

- [`subtable_offsets`](#subtable_offsets) - Array of offsets to lookup subtables, from beginning of Lookup

---

## read_fonts::tables::layout::Lookup::subtable_offsets

*Function*

Array of offsets to lookup subtables, from beginning of Lookup
table

```rust
fn subtable_offsets(self: &Self) -> &'a [BigEndian<Offset16>]
```



