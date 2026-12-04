**read_fonts > tables > gdef > MarkGlyphSets**

# Module: tables::gdef::MarkGlyphSets

## Contents

**Functions**

- [`coverage_offsets`](#coverage_offsets) - Array of offsets to mark glyph set coverage tables, from the

---

## read_fonts::tables::gdef::MarkGlyphSets::coverage_offsets

*Function*

Array of offsets to mark glyph set coverage tables, from the
start of the MarkGlyphSets table.

```rust
fn coverage_offsets(self: &Self) -> &'a [BigEndian<Offset32>]
```



