**fontique > charmap**

# Module: charmap

## Contents

**Structs**

- [`Charmap`](#charmap) - Mapping from Unicode codepoints to nominal glyph identifiers.
- [`CharmapIndex`](#charmapindex) - Metadata for constructing a character map from font data.

---

## fontique::charmap::Charmap

*Struct*

Mapping from Unicode codepoints to nominal glyph identifiers.

**Generic Parameters:**
- 'a

**Methods:**

- `fn map<impl Into<u32>>(self: &Self, codepoint: impl Trait) -> Option<u32>` - Returns the glyph identifier for the given codepoint.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## fontique::charmap::CharmapIndex

*Struct*

Metadata for constructing a character map from font data.

**Methods:**

- `fn charmap<'a>(self: &Self, font_data: &'a [u8]) -> Option<Charmap<'a>>` - Creates a character map from the given font data.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



