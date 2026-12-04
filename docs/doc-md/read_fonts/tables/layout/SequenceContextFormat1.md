**read_fonts > tables > layout > SequenceContextFormat1**

# Module: tables::layout::SequenceContextFormat1

## Contents

**Functions**

- [`coverage_offset`](#coverage_offset) - Offset to Coverage table, from beginning of
- [`seq_rule_set_offsets`](#seq_rule_set_offsets) - Array of offsets to SequenceRuleSet tables, from beginning of

---

## read_fonts::tables::layout::SequenceContextFormat1::coverage_offset

*Function*

Offset to Coverage table, from beginning of
SequenceContextFormat1 table

```rust
fn coverage_offset(self: &Self) -> Offset16
```



## read_fonts::tables::layout::SequenceContextFormat1::seq_rule_set_offsets

*Function*

Array of offsets to SequenceRuleSet tables, from beginning of
SequenceContextFormat1 table (offsets may be NULL)

```rust
fn seq_rule_set_offsets(self: &Self) -> &'a [BigEndian<Nullable<Offset16>>]
```



