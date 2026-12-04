**read_fonts > tables > layout > ChainedSequenceContextFormat2**

# Module: tables::layout::ChainedSequenceContextFormat2

## Contents

**Functions**

- [`backtrack_class_def_offset`](#backtrack_class_def_offset) - Offset to ClassDef table containing backtrack sequence context,
- [`chained_class_seq_rule_set_offsets`](#chained_class_seq_rule_set_offsets) - Array of offsets to ChainedClassSequenceRuleSet tables, from
- [`coverage_offset`](#coverage_offset) - Offset to Coverage table, from beginning of
- [`input_class_def_offset`](#input_class_def_offset) - Offset to ClassDef table containing input sequence context,
- [`lookahead_class_def_offset`](#lookahead_class_def_offset) - Offset to ClassDef table containing lookahead sequence context,

---

## read_fonts::tables::layout::ChainedSequenceContextFormat2::backtrack_class_def_offset

*Function*

Offset to ClassDef table containing backtrack sequence context,
from beginning of ChainedSequenceContextFormat2 table

```rust
fn backtrack_class_def_offset(self: &Self) -> Offset16
```



## read_fonts::tables::layout::ChainedSequenceContextFormat2::chained_class_seq_rule_set_offsets

*Function*

Array of offsets to ChainedClassSequenceRuleSet tables, from
beginning of ChainedSequenceContextFormat2 table (may be NULL)

```rust
fn chained_class_seq_rule_set_offsets(self: &Self) -> &'a [BigEndian<Nullable<Offset16>>]
```



## read_fonts::tables::layout::ChainedSequenceContextFormat2::coverage_offset

*Function*

Offset to Coverage table, from beginning of
ChainedSequenceContextFormat2 table

```rust
fn coverage_offset(self: &Self) -> Offset16
```



## read_fonts::tables::layout::ChainedSequenceContextFormat2::input_class_def_offset

*Function*

Offset to ClassDef table containing input sequence context,
from beginning of ChainedSequenceContextFormat2 table

```rust
fn input_class_def_offset(self: &Self) -> Offset16
```



## read_fonts::tables::layout::ChainedSequenceContextFormat2::lookahead_class_def_offset

*Function*

Offset to ClassDef table containing lookahead sequence context,
from beginning of ChainedSequenceContextFormat2 table

```rust
fn lookahead_class_def_offset(self: &Self) -> Offset16
```



