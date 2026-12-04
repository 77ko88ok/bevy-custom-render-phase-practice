**read_fonts > tables > cmap > Cmap**

# Module: tables::cmap::Cmap

## Contents

**Functions**

- [`map_codepoint`](#map_codepoint) - Map a codepoint to a nominal glyph identifier

---

## read_fonts::tables::cmap::Cmap::map_codepoint

*Function*

Map a codepoint to a nominal glyph identifier

This uses the first available subtable that provides a valid mapping.

# Note:

Mapping logic is currently only implemented for the most common subtable
formats.

```rust
fn map_codepoint<impl Into<u32>>(self: &Self, codepoint: impl Trait) -> Option<GlyphId>
```



