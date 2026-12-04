**read_fonts > tables > layout > ChainedSequenceContextFormat3**

# Module: tables::layout::ChainedSequenceContextFormat3

## Contents

**Functions**

- [`backtrack_coverage_offsets`](#backtrack_coverage_offsets) - Array of offsets to coverage tables for the backtrack sequence
- [`input_coverage_offsets`](#input_coverage_offsets) - Array of offsets to coverage tables for the input sequence
- [`lookahead_coverage_offsets`](#lookahead_coverage_offsets) - Array of offsets to coverage tables for the lookahead sequence

---

## read_fonts::tables::layout::ChainedSequenceContextFormat3::backtrack_coverage_offsets

*Function*

Array of offsets to coverage tables for the backtrack sequence

```rust
fn backtrack_coverage_offsets(self: &Self) -> &'a [BigEndian<Offset16>]
```



## read_fonts::tables::layout::ChainedSequenceContextFormat3::input_coverage_offsets

*Function*

Array of offsets to coverage tables for the input sequence

```rust
fn input_coverage_offsets(self: &Self) -> &'a [BigEndian<Offset16>]
```



## read_fonts::tables::layout::ChainedSequenceContextFormat3::lookahead_coverage_offsets

*Function*

Array of offsets to coverage tables for the lookahead sequence

```rust
fn lookahead_coverage_offsets(self: &Self) -> &'a [BigEndian<Offset16>]
```



