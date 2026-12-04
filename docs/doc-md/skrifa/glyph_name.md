**skrifa > glyph_name**

# Module: glyph_name

## Contents

**Structs**

- [`GlyphName`](#glyphname) - The name of a glyph.
- [`GlyphNames`](#glyphnames) - Mapping from glyph identifiers to names.

**Enums**

- [`GlyphNameSource`](#glyphnamesource) - Specifies the chosen source for glyph names.

---

## skrifa::glyph_name::GlyphName

*Struct*

The name of a glyph.

**Methods:**

- `fn as_str(self: &Self) -> &str` - Returns the underlying name as a string.
- `fn is_synthesized(self: &Self) -> bool` - Returns true if the glyph name was synthesized, i.e. not found in any

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &&str) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## skrifa::glyph_name::GlyphNameSource

*Enum*

Specifies the chosen source for glyph names.

**Variants:**
- `Post` - Glyph names are sourced from the `post` table.
- `Cff` - Glyph names are sourced from the `CFF` table.
- `Synthesized` - Glyph names are synthesized in the format `gidDDD` where `DDD` is

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## skrifa::glyph_name::GlyphNames

*Struct*

Mapping from glyph identifiers to names.

This sources glyph names from the `post` and `CFF` tables in that order.
If glyph names are not available in either, then they are synthesized
as `gidDDD` where `DDD` is the glyph identifier in decimal. Use the
[`source`](Self::source) to determine which source was chosen.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(font: &FontRef<'a>) -> Self` - Creates a new object for accessing glyph names from the given font.
- `fn source(self: &Self) -> GlyphNameSource` - Returns the chosen source for glyph names.
- `fn num_glyphs(self: &Self) -> u32` - Returns the number of glyphs in the font.
- `fn get(self: &Self, glyph_id: GlyphId) -> Option<GlyphName>` - Returns the name for the given glyph identifier.
- `fn iter(self: &Self) -> impl Trait` - Returns an iterator yielding the identifier and name for all glyphs in

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



