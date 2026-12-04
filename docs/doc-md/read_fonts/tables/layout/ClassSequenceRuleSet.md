**read_fonts > tables > layout > ClassSequenceRuleSet**

# Module: tables::layout::ClassSequenceRuleSet

## Contents

**Functions**

- [`class_seq_rule_offsets`](#class_seq_rule_offsets) - Array of offsets to ClassSequenceRule tables, from beginning of

---

## read_fonts::tables::layout::ClassSequenceRuleSet::class_seq_rule_offsets

*Function*

Array of offsets to ClassSequenceRule tables, from beginning of
ClassSequenceRuleSet table

```rust
fn class_seq_rule_offsets(self: &Self) -> &'a [BigEndian<Offset16>]
```



