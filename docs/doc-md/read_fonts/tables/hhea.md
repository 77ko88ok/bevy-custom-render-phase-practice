**read_fonts > tables > hhea**

# Module: tables::hhea

## Contents

**Structs**

- [`Hhea`](#hhea) - [hhea](https://docs.microsoft.com/en-us/typography/opentype/spec/hhea) Horizontal Header Table

---

## read_fonts::tables::hhea::Hhea

*Struct*

[hhea](https://docs.microsoft.com/en-us/typography/opentype/spec/hhea) Horizontal Header Table

**Generic Parameters:**
- 'a

**Methods:**

- `fn number_of_long_metrics(self: &Self) -> u16`
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> MajorMinor` - The major/minor version (1, 0)
- `fn ascender(self: &Self) -> FWord` - Typographic ascent.
- `fn descender(self: &Self) -> FWord` - Typographic descent.
- `fn line_gap(self: &Self) -> FWord` - Typographic line gap. Negative LineGap values are treated as
- `fn advance_width_max(self: &Self) -> UfWord` - Maximum advance width value in 'hmtx' table.
- `fn min_left_side_bearing(self: &Self) -> FWord` - Minimum left sidebearing value in 'hmtx' table for glyphs with
- `fn min_right_side_bearing(self: &Self) -> FWord` - Minimum right sidebearing value; calculated as min(aw - (lsb +
- `fn x_max_extent(self: &Self) -> FWord` - Max(lsb + (xMax-xMin))
- `fn caret_slope_rise(self: &Self) -> i16` - Used to calculate the slope of the cursor (rise/run); 1 for
- `fn caret_slope_run(self: &Self) -> i16` - 0 for vertical caret, 1 for horizontal.
- `fn caret_offset(self: &Self) -> i16` - The amount by which a slanted highlight on a glyph needs to be
- `fn metric_data_format(self: &Self) -> i16` - 0 for current format.
- `fn number_of_h_metrics(self: &Self) -> u16` - Number of hMetric entries in 'hmtx' table
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn ascender_byte_range(self: &Self) -> Range<usize>`
- `fn descender_byte_range(self: &Self) -> Range<usize>`
- `fn line_gap_byte_range(self: &Self) -> Range<usize>`
- `fn advance_width_max_byte_range(self: &Self) -> Range<usize>`
- `fn min_left_side_bearing_byte_range(self: &Self) -> Range<usize>`
- `fn min_right_side_bearing_byte_range(self: &Self) -> Range<usize>`
- `fn x_max_extent_byte_range(self: &Self) -> Range<usize>`
- `fn caret_slope_rise_byte_range(self: &Self) -> Range<usize>`
- `fn caret_slope_run_byte_range(self: &Self) -> Range<usize>`
- `fn caret_offset_byte_range(self: &Self) -> Range<usize>`
- `fn reserved1_byte_range(self: &Self) -> Range<usize>`
- `fn reserved2_byte_range(self: &Self) -> Range<usize>`
- `fn reserved3_byte_range(self: &Self) -> Range<usize>`
- `fn reserved4_byte_range(self: &Self) -> Range<usize>`
- `fn metric_data_format_byte_range(self: &Self) -> Range<usize>`
- `fn number_of_h_metrics_byte_range(self: &Self) -> Range<usize>`

**Traits:** TopLevelTable

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`



