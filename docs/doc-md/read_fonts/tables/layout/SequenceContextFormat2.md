**read_fonts > tables > layout > SequenceContextFormat2**

# Module: tables::layout::SequenceContextFormat2

## Contents

**Functions**

- [`class_def_offset`](#class_def_offset) - Offset to ClassDef table, from beginning of
- [`class_seq_rule_set_offsets`](#class_seq_rule_set_offsets) - Array of offsets to ClassSequenceRuleSet tables, from beginning
- [`coverage_offset`](#coverage_offset) - Offset to Coverage table, from beginning of

---

## read_fonts::tables::layout::SequenceContextFormat2::class_def_offset

*Function*

Offset to ClassDef table, from beginning of
SequenceContextFormat2 table

```rust
fn class_def_offset(self: &Self) -> Offset16
```



## read_fonts::tables::layout::SequenceContextFormat2::class_seq_rule_set_offsets

*Function*

Array of offsets to ClassSequenceRuleSet tables, from beginning
of SequenceContextFormat2 table (may be NULL)

```rust
fn class_seq_rule_set_offsets(self: &Self) -> &'a [BigEndian<Nullable<Offset16>>]
```



## read_fonts::tables::layout::SequenceContextFormat2::coverage_offset

*Function*

Offset to Coverage table, from beginning of
SequenceContextFormat2 table

```rust
fn coverage_offset(self: &Self) -> Offset16
```



