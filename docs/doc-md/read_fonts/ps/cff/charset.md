**read_fonts > ps > cff > charset**

# Module: ps::cff::charset

## Contents

**Structs**

- [`Charset`](#charset) - Character set for mapping from glyph to string identifiers.
- [`Iter`](#iter) - Iterator over the glyph and string identifier mappings in a character set.

**Enums**

- [`CharsetKind`](#charsetkind) - Predefined and custom character sets.

---

## read_fonts::ps::cff::charset::Charset

*Struct*

Character set for mapping from glyph to string identifiers.

See <https://adobe-type-tools.github.io/font-tech-notes/pdfs/5176.CFF.pdf#page=21>

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(cff_data: FontData<'a>, charset_offset: usize, num_glyphs: u32) -> Result<Self, ReadError>`
- `fn kind(self: &Self) -> &CharsetKind<'a>`
- `fn num_glyphs(self: &Self) -> u32`
- `fn string_id(self: &Self, glyph_id: GlyphId) -> Result<Sid, ReadError>` - Returns the string identifier for the given glyph identifier.
- `fn glyph_id(self: &Self, string_id: Sid) -> Result<GlyphId, ReadError>` - Returns the glyph identifier for the given string identifier.
- `fn iter(self: &Self) -> Iter<'a>` - Returns an iterator over all of the glyph and string identifier

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::ps::cff::charset::CharsetKind

*Enum*

Predefined and custom character sets.

**Generic Parameters:**
- 'a

**Variants:**
- `IsoAdobe`
- `Expert`
- `ExpertSubset`
- `Custom(CustomCharset<'a>)`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::ps::cff::charset::Iter

*Struct*

Iterator over the glyph and string identifier mappings in a character set.

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



