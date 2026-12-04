**read_fonts > tables > gpos > PairPosFormat1**

# Module: tables::gpos::PairPosFormat1

## Contents

**Functions**

- [`coverage_offset`](#coverage_offset) - Offset to Coverage table, from beginning of PairPos subtable.
- [`pair_set_offsets`](#pair_set_offsets) - Array of offsets to PairSet tables. Offsets are from beginning

---

## read_fonts::tables::gpos::PairPosFormat1::coverage_offset

*Function*

Offset to Coverage table, from beginning of PairPos subtable.

```rust
fn coverage_offset(self: &Self) -> Offset16
```



## read_fonts::tables::gpos::PairPosFormat1::pair_set_offsets

*Function*

Array of offsets to PairSet tables. Offsets are from beginning
of PairPos subtable, ordered by Coverage Index.

```rust
fn pair_set_offsets(self: &Self) -> &'a [BigEndian<Offset16>]
```



