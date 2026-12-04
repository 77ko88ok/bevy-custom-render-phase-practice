**read_fonts > tables > gsub > AlternateSubstFormat1**

# Module: tables::gsub::AlternateSubstFormat1

## Contents

**Functions**

- [`alternate_set_offsets`](#alternate_set_offsets) - Array of offsets to AlternateSet tables. Offsets are from
- [`coverage_offset`](#coverage_offset) - Offset to Coverage table, from beginning of substitution

---

## read_fonts::tables::gsub::AlternateSubstFormat1::alternate_set_offsets

*Function*

Array of offsets to AlternateSet tables. Offsets are from
beginning of substitution subtable, ordered by Coverage index

```rust
fn alternate_set_offsets(self: &Self) -> &'a [BigEndian<Offset16>]
```



## read_fonts::tables::gsub::AlternateSubstFormat1::coverage_offset

*Function*

Offset to Coverage table, from beginning of substitution
subtable

```rust
fn coverage_offset(self: &Self) -> Offset16
```



