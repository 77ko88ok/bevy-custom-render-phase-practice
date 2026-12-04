**read_fonts > tables > ankr**

# Module: tables::ankr

## Contents

**Structs**

- [`AnchorPoint`](#anchorpoint) - Individual anchor point.
- [`Ankr`](#ankr) - The [anchor point](https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6ankr.html) table.
- [`GlyphDataEntry`](#glyphdataentry)

---

## read_fonts::tables::ankr::AnchorPoint

*Struct*

Individual anchor point.

**Fields:**
- `x: BigEndian<i16>`
- `y: BigEndian<i16>`

**Methods:**

- `fn x(self: &Self) -> i16`
- `fn y(self: &Self) -> i16`

**Traits:** Copy, Eq, Zeroable, AnyBitPattern, FixedSize

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## read_fonts::tables::ankr::Ankr

*Struct*

The [anchor point](https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6ankr.html) table.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> u16` - Version number (set to zero).
- `fn flags(self: &Self) -> u16` - Flags (currently unused; set to zero).
- `fn lookup_table_offset(self: &Self) -> Offset32` - Offset to the table's lookup table; currently this is always `0x0000000C`.
- `fn lookup_table(self: &Self) -> Result<LookupU16<'a>, ReadError>` - Attempt to resolve [`lookup_table_offset`][Self::lookup_table_offset].
- `fn glyph_data_table_offset(self: &Self) -> u32` - Offset to the glyph data table.
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn flags_byte_range(self: &Self) -> Range<usize>`
- `fn lookup_table_offset_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_data_table_offset_byte_range(self: &Self) -> Range<usize>`
- `fn anchor_points(self: &Self, glyph_id: GlyphId) -> Result<&'a [AnchorPoint], ReadError>` - Returns the set of anchor points for the given glyph.

**Traits:** TopLevelTable

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::ankr::GlyphDataEntry

*Struct*

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn num_points(self: &Self) -> u32` - Number of anchor points for this glyph.
- `fn anchor_points(self: &Self) -> &'a [AnchorPoint]` - Individual anchor points.
- `fn num_points_byte_range(self: &Self) -> Range<usize>`
- `fn anchor_points_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



