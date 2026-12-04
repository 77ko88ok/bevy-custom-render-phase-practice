**read_fonts > tables > gsub > LigatureSet**

# Module: tables::gsub::LigatureSet

## Contents

**Functions**

- [`ligature_offsets`](#ligature_offsets) - Array of offsets to Ligature tables. Offsets are from beginning

---

## read_fonts::tables::gsub::LigatureSet::ligature_offsets

*Function*

Array of offsets to Ligature tables. Offsets are from beginning
of LigatureSet table, ordered by preference.

```rust
fn ligature_offsets(self: &Self) -> &'a [BigEndian<Offset16>]
```



