**read_fonts > tables > post**

# Module: tables::post

## Contents

**Structs**

- [`PString`](#pstring) - A string in the post table.
- [`Post`](#post) - [post (PostScript)](https://docs.microsoft.com/en-us/typography/opentype/spec/post#header) table

**Statics**

- [`DEFAULT_GLYPH_NAMES`](#default_glyph_names) - The 258 glyph names defined for Macintosh TrueType fonts

---

## read_fonts::tables::post::DEFAULT_GLYPH_NAMES

*Static*

The 258 glyph names defined for Macintosh TrueType fonts

```rust
static DEFAULT_GLYPH_NAMES: [&str; 258]
```



## read_fonts::tables::post::PString

*Struct*

A string in the post table.

This is basically just a newtype that knows how to parse from a Pascal-style
string.

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`

**Methods:**

- `fn as_str(self: &Self) -> &'a str`

**Traits:** VarSize, Eq, Copy

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, other: &&str) -> bool`



## read_fonts::tables::post::Post

*Struct*

[post (PostScript)](https://docs.microsoft.com/en-us/typography/opentype/spec/post#header) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> Version16Dot16` - 0x00010000 for version 1.0 0x00020000 for version 2.0
- `fn italic_angle(self: &Self) -> Fixed` - Italic angle in counter-clockwise degrees from the vertical.
- `fn underline_position(self: &Self) -> FWord` - This is the suggested distance of the top of the underline from
- `fn underline_thickness(self: &Self) -> FWord` - Suggested values for the underline thickness. In general, the
- `fn is_fixed_pitch(self: &Self) -> u32` - Set to 0 if the font is proportionally spaced, non-zero if the
- `fn min_mem_type42(self: &Self) -> u32` - Minimum memory usage when an OpenType font is downloaded.
- `fn max_mem_type42(self: &Self) -> u32` - Maximum memory usage when an OpenType font is downloaded.
- `fn min_mem_type1(self: &Self) -> u32` - Minimum memory usage when an OpenType font is downloaded as a
- `fn max_mem_type1(self: &Self) -> u32` - Maximum memory usage when an OpenType font is downloaded as a
- `fn num_glyphs(self: &Self) -> Option<u16>` - Number of glyphs (this should be the same as numGlyphs in
- `fn glyph_name_index(self: &Self) -> Option<&'a [BigEndian<u16>]>` - Array of indices into the string data. See below for details.
- `fn string_data(self: &Self) -> Option<VarLenArray<'a, PString<'a>>>` - Storage for the string data.
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn italic_angle_byte_range(self: &Self) -> Range<usize>`
- `fn underline_position_byte_range(self: &Self) -> Range<usize>`
- `fn underline_thickness_byte_range(self: &Self) -> Range<usize>`
- `fn is_fixed_pitch_byte_range(self: &Self) -> Range<usize>`
- `fn min_mem_type42_byte_range(self: &Self) -> Range<usize>`
- `fn max_mem_type42_byte_range(self: &Self) -> Range<usize>`
- `fn min_mem_type1_byte_range(self: &Self) -> Range<usize>`
- `fn max_mem_type1_byte_range(self: &Self) -> Range<usize>`
- `fn num_glyphs_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_name_index_byte_range(self: &Self) -> Range<usize>`
- `fn string_data_byte_range(self: &Self) -> Range<usize>`
- `fn num_names(self: &Self) -> usize` - The number of glyph names covered by this table
- `fn glyph_name(self: &Self, glyph_id: GlyphId16) -> Option<&str>`

**Traits:** TopLevelTable

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



