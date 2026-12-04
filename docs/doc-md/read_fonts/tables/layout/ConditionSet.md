**read_fonts > tables > layout > ConditionSet**

# Module: tables::layout::ConditionSet

## Contents

**Functions**

- [`condition_offsets`](#condition_offsets) - Array of offsets to condition tables, from beginning of the

---

## read_fonts::tables::layout::ConditionSet::condition_offsets

*Function*

Array of offsets to condition tables, from beginning of the
ConditionSet table.

```rust
fn condition_offsets(self: &Self) -> &'a [BigEndian<Offset32>]
```



