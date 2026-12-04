**read_fonts > tables > gsub > LigatureSubstFormat1**

# Module: tables::gsub::LigatureSubstFormat1

## Contents

**Functions**

- [`coverage_offset`](#coverage_offset) - Offset to Coverage table, from beginning of substitution
- [`ligature_set_offsets`](#ligature_set_offsets) - Array of offsets to LigatureSet tables. Offsets are from

---

## read_fonts::tables::gsub::LigatureSubstFormat1::coverage_offset

*Function*

Offset to Coverage table, from beginning of substitution
subtable

```rust
fn coverage_offset(self: &Self) -> Offset16
```



## read_fonts::tables::gsub::LigatureSubstFormat1::ligature_set_offsets

*Function*

Array of offsets to LigatureSet tables. Offsets are from
beginning of substitution subtable, ordered by Coverage index

```rust
fn ligature_set_offsets(self: &Self) -> &'a [BigEndian<Offset16>]
```



