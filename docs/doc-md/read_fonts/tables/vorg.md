**read_fonts > tables > vorg**

# Module: tables::vorg

## Contents

**Structs**

- [`VertOriginYMetrics`](#vertoriginymetrics) - Vertical origin Y metrics record.
- [`Vorg`](#vorg) - The [VORG (Vertical Origin)](https://docs.microsoft.com/en-us/typography/opentype/spec/vorg) table.

---

## read_fonts::tables::vorg::VertOriginYMetrics

*Struct*

Vertical origin Y metrics record.

**Fields:**
- `glyph_index: BigEndian<GlyphId16>` - Glyph index.
- `vert_origin_y: BigEndian<i16>` - Y coordinate, in the font’s design coordinate system, of the glyph’s vertical origin.

**Methods:**

- `fn glyph_index(self: &Self) -> GlyphId16` - Glyph index.
- `fn vert_origin_y(self: &Self) -> i16` - Y coordinate, in the font’s design coordinate system, of the glyph’s vertical origin.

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



## read_fonts::tables::vorg::Vorg

*Struct*

The [VORG (Vertical Origin)](https://docs.microsoft.com/en-us/typography/opentype/spec/vorg) table.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> MajorMinor` - Major/minor version number. Set to 1.0.
- `fn default_vert_origin_y(self: &Self) -> i16` - The y coordinate of a glyph’s vertical origin, in the font’s design
- `fn num_vert_origin_y_metrics(self: &Self) -> u16` - Number of elements in the vertOriginYMetrics array.
- `fn vert_origin_y_metrics(self: &Self) -> &'a [VertOriginYMetrics]` - Array of VertOriginYMetrics records, sorted by glyph ID.
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn default_vert_origin_y_byte_range(self: &Self) -> Range<usize>`
- `fn num_vert_origin_y_metrics_byte_range(self: &Self) -> Range<usize>`
- `fn vert_origin_y_metrics_byte_range(self: &Self) -> Range<usize>`
- `fn vertical_origin_y(self: &Self, glyph_id: GlyphId) -> i16` - Returns the y coordinate of the of the glyph's vertical origin.

**Traits:** TopLevelTable

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



