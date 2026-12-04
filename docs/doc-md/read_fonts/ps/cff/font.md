**read_fonts > ps > cff > font**

# Module: ps::cff::font

## Contents

**Structs**

- [`CffFontRef`](#cfffontref) - A CFF or CFF2 font.
- [`Encoding`](#encoding) - Mapping from character codes to glyph identifiers.
- [`Metadata`](#metadata) - Extra metadata for a CFF font.
- [`Subfont`](#subfont) - Metadata for a CFF subfont.

---

## read_fonts::ps::cff::font::CffFontRef

*Struct*

A CFF or CFF2 font.

The source data may be a raw CFF blob as embedded in a PDF or the content
of a CFF or CFF2 table in an OpenType font.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(data: &'a [u8], top_dict_index: u32, upem: Option<i32>) -> Result<Self, Error>` - Creates a new font for the given CFF or CFF2 data.
- `fn new_cff(data: &'a [u8], top_dict_index: u32, upem: Option<i32>) -> Result<Self, Error>` - Creates a new font for the given CFF data.
- `fn new_cff2(data: &'a [u8], upem: Option<i32>) -> Result<Self, Error>` - Creates a new font for the given CFF2 data.
- `fn data(self: &Self) -> &'a [u8]` - Returns the raw CFF blob.
- `fn version(self: &Self) -> u16` - Returns the CFF version (either 1 or 2).
- `fn metadata(self: &Self) -> Option<Metadata<'a>>` - Returns additional metadata such as font names and metrics.
- `fn is_cid(self: &Self) -> bool` - Returns true if this is a CID-keyed font.
- `fn global_subrs(self: &Self) -> &Index<'a>` - Returns the global subroutine index.
- `fn num_glyphs(self: &Self) -> u32` - Returns the number of glyphs in the CFF font.
- `fn charstrings(self: &Self) -> &Index<'a>` - Returns the charstring index.
- `fn strings(self: &Self) -> Option<&Index<'a>>` - Returns the string index.
- `fn string(self: &Self, sid: Sid) -> Option<&'a [u8]>` - Returns the string for the given identifier.
- `fn charset(self: &Self) -> Option<Charset<'a>>` - Returns the mapping for glyph identifiers.
- `fn encoding(self: &Self) -> Option<Encoding<'a>>` - Returns the mapping from character codes to glyph identifiers.
- `fn matrix(self: &Self) -> Option<&ScaledFontMatrix>` - Returns the top level font matrix.
- `fn upem(self: &Self) -> i32` - Returns the units per em.
- `fn var_store(self: &Self) -> Option<&ItemVariationStore<'a>>` - Returns the item variation store.
- `fn num_subfonts(self: &Self) -> u16` - Returns the number of available subfonts.
- `fn subfont_index(self: &Self, gid: GlyphId) -> Option<u16>` - Returns the subfont index for the given glyph.
- `fn subfont(self: &Self, index: u16, coords: &[F2Dot14]) -> Result<Subfont, Error>` - Returns the subfont with the given index and normalized variation
- `fn subfont_hinted(self: &Self, index: u16, coords: &[F2Dot14]) -> Result<(Subfont, HintingParams), Error>` - Returns the subfont and hinting parameters for the given index and
- `fn transform(self: &Self, subfont: &Subfont, ppem: Option<f32>) -> Transform` - Returns the effective transform for the given subfont and optional size
- `fn evaluate_charstring<impl CommandSink>(self: &Self, subfont: &Subfont, gid: GlyphId, coords: &[F2Dot14], sink: & mut impl Trait) -> Result<Option<Fixed>, Error>` - Evaluates the charstring for the requested glyph and sends the results
- `fn draw<impl OutlinePen>(self: &Self, subfont: &Subfont, gid: GlyphId, coords: &[F2Dot14], ppem: Option<f32>, pen: & mut impl Trait) -> Result<Option<f32>, Error>` - Draws the glyph with an optional size in ppem to the given pen.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::ps::cff::font::Encoding

*Struct*

Mapping from character codes to glyph identifiers.

**Generic Parameters:**
- 'a

**Methods:**

- `fn predefined(self: &Self) -> Option<PredefinedEncoding>` - Returns the predefined encoding, if any. Otherwise this is a custom
- `fn charset(self: &Self) -> &Charset<'a>` - Returns the associated character set.
- `fn map(self: &Self, code: u8) -> Option<GlyphId>` - Maps a character code to a glyph identifier.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::ps::cff::font::Metadata

*Struct*

Extra metadata for a CFF font.

This is accessed separately because this information is redundant when a
CFF blob is used in an OpenType font.

**Generic Parameters:**
- 'a

**Methods:**

- `fn name(self: &Self) -> Option<&'a str>` - Returns the PostScript name.
- `fn full_name(self: &Self) -> Option<&'a str>` - Returns the full font name.
- `fn family_name(self: &Self) -> Option<&'a str>` - Returns the font family name.
- `fn weight(self: &Self) -> Option<&'a str>` - Returns the weight or style name.
- `fn italic_angle(self: &Self) -> Fixed` - Returns the italic angle.
- `fn is_fixed_pitch(self: &Self) -> bool` - Returns true if the glyphs in this font have the same width.
- `fn underline_position(self: &Self) -> Fixed` - Returns the position of the top of an underline decoration.
- `fn underline_thickness(self: &Self) -> Fixed` - Returns the suggested size for an underline decoration.
- `fn bbox(self: &Self) -> BoundingBox<Fixed>` - Returns the font bounding box.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::ps::cff::font::Subfont

*Struct*

Metadata for a CFF subfont.

A subfont is the collection of data read from both the
[Font DICT](https://adobe-type-tools.github.io/font-tech-notes/pdfs/5176.CFF.pdf#page=28)
and [Private Dict](https://adobe-type-tools.github.io/font-tech-notes/pdfs/5176.CFF.pdf#page=24)
structures. These determine the set of subroutines, metrics and hinting
parameters for some group of glyphs.

Use [CffFontRef::subfont_index] to determine the subfont index for a
particular glyph and then [CffFontRef::subfont] (or
[CffFontRef::subfont_hinted]) to retrieve the associated subfont.

**Methods:**

- `fn subrs_offset(self: &Self) -> u32` - Returns the offset to the local subroutine index from the start of the
- `fn default_width(self: &Self) -> Option<Fixed>` - Returns the default advance width.
- `fn nominal_width(self: &Self) -> Fixed` - Returns the nominal advance width.
- `fn matrix(self: &Self) -> Option<&ScaledFontMatrix>` - Returns the font matrix.
- `fn vs_index(self: &Self) -> u16` - Returns the default variation store index.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



