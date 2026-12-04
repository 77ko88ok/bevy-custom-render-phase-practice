**swash > charmap**

# Module: charmap

## Contents

**Structs**

- [`Charmap`](#charmap) - Maps characters to nominal glyph identifiers.
- [`CharmapProxy`](#charmapproxy) - Proxy for rematerializing a character map.

---

## swash::charmap::Charmap

*Struct*

Maps characters to nominal glyph identifiers.

**Generic Parameters:**
- 'a

**Methods:**

- `fn from_font(font: &FontRef<'a>) -> Self` - Creates a character map from the specified font.
- `fn proxy(self: &Self) -> CharmapProxy` - Returns the associated proxy.
- `fn map<impl Into<u32>>(self: &Self, codepoint: impl Trait) -> GlyphId` - Returns a nominal glyph identifier for the specified codepoint.
- `fn enumerate<impl FnMut(u32, GlyphId)>(self: &Self, f: impl Trait)` - Invokes the specified closure with all codepoint/glyph identifier

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## swash::charmap::CharmapProxy

*Struct*

Proxy for rematerializing a character map.

**Tuple Struct**: `()`

**Methods:**

- `fn from_font(font: &FontRef) -> Self` - Creates character map proxy from the specified font.
- `fn materialize<'a>(self: &Self, font: &FontRef<'a>) -> Charmap<'a>` - Materializes a character map from the specified font. This proxy must

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



