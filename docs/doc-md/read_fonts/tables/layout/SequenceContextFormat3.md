**read_fonts > tables > layout > SequenceContextFormat3**

# Module: tables::layout::SequenceContextFormat3

## Contents

**Functions**

- [`coverage_offsets`](#coverage_offsets) - Array of offsets to Coverage tables, from beginning of

---

## read_fonts::tables::layout::SequenceContextFormat3::coverage_offsets

*Function*

Array of offsets to Coverage tables, from beginning of
SequenceContextFormat3 subtable

```rust
fn coverage_offsets(self: &Self) -> &'a [BigEndian<Offset16>]
```



