**read_fonts > tables > svg**

# Module: tables::svg

## Contents

**Structs**

- [`SVGDocumentList`](#svgdocumentlist) - [SVGDocumentList](https://learn.microsoft.com/en-us/typography/opentype/spec/svg)
- [`SVGDocumentRecord`](#svgdocumentrecord) - [SVGDocumentRecord](https://learn.microsoft.com/en-us/typography/opentype/spec/svg)
- [`Svg`](#svg) - The [SVG](https://learn.microsoft.com/en-us/typography/opentype/spec/svg) table

---

## read_fonts::tables::svg::SVGDocumentList

*Struct*

[SVGDocumentList](https://learn.microsoft.com/en-us/typography/opentype/spec/svg)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn num_entries(self: &Self) -> u16` - Number of SVGDocumentRecords. Must be non-zero.
- `fn document_records(self: &Self) -> &'a [SVGDocumentRecord]` - Array of SVGDocumentRecords.
- `fn num_entries_byte_range(self: &Self) -> Range<usize>`
- `fn document_records_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::svg::SVGDocumentRecord

*Struct*

[SVGDocumentRecord](https://learn.microsoft.com/en-us/typography/opentype/spec/svg)

**Fields:**
- `start_glyph_id: BigEndian<GlyphId16>` - The first glyph ID for the range covered by this record.
- `end_glyph_id: BigEndian<GlyphId16>` - The last glyph ID for the range covered by this record.
- `svg_doc_offset: BigEndian<u32>` - Offset from the beginning of the SVGDocumentList to an SVG
- `svg_doc_length: BigEndian<u32>` - Length of the SVG document data. Must be non-zero.

**Methods:**

- `fn start_glyph_id(self: &Self) -> GlyphId16` - The first glyph ID for the range covered by this record.
- `fn end_glyph_id(self: &Self) -> GlyphId16` - The last glyph ID for the range covered by this record.
- `fn svg_doc_offset(self: &Self) -> u32` - Offset from the beginning of the SVGDocumentList to an SVG
- `fn svg_doc_length(self: &Self) -> u32` - Length of the SVG document data. Must be non-zero.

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



## read_fonts::tables::svg::Svg

*Struct*

The [SVG](https://learn.microsoft.com/en-us/typography/opentype/spec/svg) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> u16` - Table version (starting at 0). Set to 0.
- `fn svg_document_list_offset(self: &Self) -> Offset32` - Offset to the SVGDocumentList, from the start of the SVG table.
- `fn svg_document_list(self: &Self) -> Result<SVGDocumentList<'a>, ReadError>` - Attempt to resolve [`svg_document_list_offset`][Self::svg_document_list_offset].
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn svg_document_list_offset_byte_range(self: &Self) -> Range<usize>`
- `fn _reserved_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_data(self: &Self, glyph_id: GlyphId) -> Result<Option<&'a [u8]>, ReadError>` - Get the raw data of the SVG document. Is not guaranteed to be valid and might be compressed.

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



