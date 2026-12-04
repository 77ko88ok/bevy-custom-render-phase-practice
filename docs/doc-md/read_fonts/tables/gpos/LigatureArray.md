**read_fonts > tables > gpos > LigatureArray**

# Module: tables::gpos::LigatureArray

## Contents

**Functions**

- [`ligature_attach_offsets`](#ligature_attach_offsets) - Array of offsets to LigatureAttach tables. Offsets are from

---

## read_fonts::tables::gpos::LigatureArray::ligature_attach_offsets

*Function*

Array of offsets to LigatureAttach tables. Offsets are from
beginning of LigatureArray table, ordered by ligatureCoverage
index.

```rust
fn ligature_attach_offsets(self: &Self) -> &'a [BigEndian<Offset16>]
```



