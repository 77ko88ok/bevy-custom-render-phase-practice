**read_fonts > tables > gdef > LigGlyph**

# Module: tables::gdef::LigGlyph

## Contents

**Functions**

- [`caret_value_offsets`](#caret_value_offsets) - Array of offsets to CaretValue tables, from beginning of

---

## read_fonts::tables::gdef::LigGlyph::caret_value_offsets

*Function*

Array of offsets to CaretValue tables, from beginning of
LigGlyph table — in increasing coordinate order

```rust
fn caret_value_offsets(self: &Self) -> &'a [BigEndian<Offset16>]
```



