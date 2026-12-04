**read_fonts > tables > layout > ChainedSequenceRuleSet**

# Module: tables::layout::ChainedSequenceRuleSet

## Contents

**Functions**

- [`chained_seq_rule_offsets`](#chained_seq_rule_offsets) - Array of offsets to ChainedSequenceRule tables, from beginning

---

## read_fonts::tables::layout::ChainedSequenceRuleSet::chained_seq_rule_offsets

*Function*

Array of offsets to ChainedSequenceRule tables, from beginning
of ChainedSequenceRuleSet table

```rust
fn chained_seq_rule_offsets(self: &Self) -> &'a [BigEndian<Offset16>]
```



