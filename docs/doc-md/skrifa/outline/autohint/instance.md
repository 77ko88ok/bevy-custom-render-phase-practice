**skrifa > outline > autohint > instance**

# Module: outline::autohint::instance

## Contents

**Structs**

- [`GlyphStyles`](#glyphstyles) - Set of derived glyph styles that are used for automatic hinting.

---

## skrifa::outline::autohint::instance::GlyphStyles

*Struct*

Set of derived glyph styles that are used for automatic hinting.

These are invariant per font so can be precomputed and reused for multiple
instances when requesting automatic hinting with [`Engine::Auto`](super::super::hint::Engine::Auto).

**Tuple Struct**: `()`

**Methods:**

- `fn new(outlines: &OutlineGlyphCollection) -> Self` - Precomputes the full set of glyph styles for the given outlines.
- `fn get(self: &Self, gid: GlyphId) -> Option<GlyphStyle>` - Returns the style for the given glyph.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



