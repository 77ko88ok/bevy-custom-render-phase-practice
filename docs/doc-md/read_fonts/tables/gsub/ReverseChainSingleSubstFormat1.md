**read_fonts > tables > gsub > ReverseChainSingleSubstFormat1**

# Module: tables::gsub::ReverseChainSingleSubstFormat1

## Contents

**Functions**

- [`backtrack_coverage_offsets`](#backtrack_coverage_offsets) - Array of offsets to coverage tables in backtrack sequence, in
- [`coverage_offset`](#coverage_offset) - Offset to Coverage table, from beginning of substitution
- [`lookahead_coverage_offsets`](#lookahead_coverage_offsets) - Array of offsets to coverage tables in lookahead sequence, in

---

## read_fonts::tables::gsub::ReverseChainSingleSubstFormat1::backtrack_coverage_offsets

*Function*

Array of offsets to coverage tables in backtrack sequence, in
glyph sequence order.

```rust
fn backtrack_coverage_offsets(self: &Self) -> &'a [BigEndian<Offset16>]
```



## read_fonts::tables::gsub::ReverseChainSingleSubstFormat1::coverage_offset

*Function*

Offset to Coverage table, from beginning of substitution
subtable.

```rust
fn coverage_offset(self: &Self) -> Offset16
```



## read_fonts::tables::gsub::ReverseChainSingleSubstFormat1::lookahead_coverage_offsets

*Function*

Array of offsets to coverage tables in lookahead sequence, in
glyph sequence order.

```rust
fn lookahead_coverage_offsets(self: &Self) -> &'a [BigEndian<Offset16>]
```



