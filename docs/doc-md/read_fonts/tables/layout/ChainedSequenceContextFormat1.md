**read_fonts > tables > layout > ChainedSequenceContextFormat1**

# Module: tables::layout::ChainedSequenceContextFormat1

## Contents

**Functions**

- [`chained_seq_rule_set_offsets`](#chained_seq_rule_set_offsets) - Array of offsets to ChainedSeqRuleSet tables, from beginning of
- [`coverage_offset`](#coverage_offset) - Offset to Coverage table, from beginning of

---

## read_fonts::tables::layout::ChainedSequenceContextFormat1::chained_seq_rule_set_offsets

*Function*

Array of offsets to ChainedSeqRuleSet tables, from beginning of
ChainedSequenceContextFormat1 table (may be NULL)

```rust
fn chained_seq_rule_set_offsets(self: &Self) -> &'a [BigEndian<Nullable<Offset16>>]
```



## read_fonts::tables::layout::ChainedSequenceContextFormat1::coverage_offset

*Function*

Offset to Coverage table, from beginning of
ChainSequenceContextFormat1 table

```rust
fn coverage_offset(self: &Self) -> Offset16
```



