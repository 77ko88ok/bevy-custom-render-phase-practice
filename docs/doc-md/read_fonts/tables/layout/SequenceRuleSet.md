**read_fonts > tables > layout > SequenceRuleSet**

# Module: tables::layout::SequenceRuleSet

## Contents

**Functions**

- [`seq_rule_offsets`](#seq_rule_offsets) - Array of offsets to SequenceRule tables, from beginning of the

---

## read_fonts::tables::layout::SequenceRuleSet::seq_rule_offsets

*Function*

Array of offsets to SequenceRule tables, from beginning of the
SequenceRuleSet table

```rust
fn seq_rule_offsets(self: &Self) -> &'a [BigEndian<Offset16>]
```



