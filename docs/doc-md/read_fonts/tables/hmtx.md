**read_fonts > tables > hmtx**

# Module: tables::hmtx

## Contents

**Structs**

- [`Hmtx`](#hmtx) - The [hmtx (Horizontal Metrics)](https://docs.microsoft.com/en-us/typography/opentype/spec/hmtx) table
- [`LongMetric`](#longmetric)

---

## read_fonts::tables::hmtx::Hmtx

*Struct*

The [hmtx (Horizontal Metrics)](https://docs.microsoft.com/en-us/typography/opentype/spec/hmtx) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn h_metrics(self: &Self) -> &'a [LongMetric]` - Paired advance width/height and left/top side bearing values for each
- `fn left_side_bearings(self: &Self) -> &'a [BigEndian<i16>]` - Leading (left/top) side bearings for glyph IDs greater than or equal to
- `fn h_metrics_byte_range(self: &Self) -> Range<usize>`
- `fn left_side_bearings_byte_range(self: &Self) -> Range<usize>`
- `fn advance(self: &Self, glyph_id: GlyphId) -> Option<u16>` - Returns the advance width for the given glyph identifier.
- `fn side_bearing(self: &Self, glyph_id: GlyphId) -> Option<i16>` - Returns the left side bearing for the given glyph identifier.
- `fn read(data: FontData<'a>, number_of_h_metrics: u16) -> Result<Self, ReadError>` - A constructor that requires additional arguments.

**Traits:** TopLevelTable, ReadArgs

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &u16) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::hmtx::LongMetric

*Struct*

**Fields:**
- `advance: BigEndian<u16>` - Advance width/height, in font design units.
- `side_bearing: BigEndian<i16>` - Glyph leading (left/top) side bearing, in font design units.

**Methods:**

- `fn advance(self: &Self) -> u16` - Advance width/height, in font design units.
- `fn side_bearing(self: &Self) -> i16` - Glyph leading (left/top) side bearing, in font design units.

**Traits:** AnyBitPattern, FixedSize, Copy, Eq, Zeroable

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



