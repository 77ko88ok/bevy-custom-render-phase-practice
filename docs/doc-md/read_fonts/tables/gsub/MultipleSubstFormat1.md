**read_fonts > tables > gsub > MultipleSubstFormat1**

# Module: tables::gsub::MultipleSubstFormat1

## Contents

**Functions**

- [`coverage_offset`](#coverage_offset) - Offset to Coverage table, from beginning of substitution
- [`sequence_offsets`](#sequence_offsets) - Array of offsets to Sequence tables. Offsets are from beginning

---

## read_fonts::tables::gsub::MultipleSubstFormat1::coverage_offset

*Function*

Offset to Coverage table, from beginning of substitution
subtable

```rust
fn coverage_offset(self: &Self) -> Offset16
```



## read_fonts::tables::gsub::MultipleSubstFormat1::sequence_offsets

*Function*

Array of offsets to Sequence tables. Offsets are from beginning
of substitution subtable, ordered by Coverage index

```rust
fn sequence_offsets(self: &Self) -> &'a [BigEndian<Offset16>]
```



