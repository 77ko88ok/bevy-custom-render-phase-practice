**read_fonts > tables > vmtx**

# Module: tables::vmtx

## Contents

**Structs**

- [`Vmtx`](#vmtx) - The [vmtx (Vertical Metrics)](https://docs.microsoft.com/en-us/typography/opentype/spec/vmtx) table

---

## read_fonts::tables::vmtx::Vmtx

*Struct*

The [vmtx (Vertical Metrics)](https://docs.microsoft.com/en-us/typography/opentype/spec/vmtx) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn read(data: FontData<'a>, number_of_long_ver_metrics: u16) -> Result<Self, ReadError>` - A constructor that requires additional arguments.
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn v_metrics(self: &Self) -> &'a [LongMetric]` - Paired advance height and top side bearing values for each
- `fn top_side_bearings(self: &Self) -> &'a [BigEndian<i16>]` - Top side bearings for glyph IDs greater than or equal to numberOfLongMetrics.
- `fn v_metrics_byte_range(self: &Self) -> Range<usize>`
- `fn top_side_bearings_byte_range(self: &Self) -> Range<usize>`
- `fn advance(self: &Self, glyph_id: GlyphId) -> Option<u16>` - Returns the advance height for the given glyph identifier.
- `fn side_bearing(self: &Self, glyph_id: GlyphId) -> Option<i16>` - Returns the top side bearing for the given glyph identifier.

**Traits:** TopLevelTable, ReadArgs

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &u16) -> Result<Self, ReadError>`
- **Default**
  - `fn default() -> Self`



