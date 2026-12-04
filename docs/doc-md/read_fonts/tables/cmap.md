**read_fonts > tables > cmap**

# Module: tables::cmap

## Contents

**Structs**

- [`Cmap`](#cmap) - [cmap](https://docs.microsoft.com/en-us/typography/opentype/spec/cmap#overview)
- [`Cmap0`](#cmap0) - [cmap Format 0](https://docs.microsoft.com/en-us/typography/opentype/spec/cmap#format-0-byte-encoding-table): Byte encoding table
- [`Cmap10`](#cmap10) - [cmap Format 10](https://docs.microsoft.com/en-us/typography/opentype/spec/cmap#format-10-trimmed-array): Tr
- [`Cmap10Iter`](#cmap10iter) - Iterator over all (codepoint, glyph identifier) pairs in
- [`Cmap12`](#cmap12) - [cmap Format 12](https://docs.microsoft.com/en-us/typography/opentype/spec/cmap#format-12-segmented-coverage): Segmented coverage
- [`Cmap12Iter`](#cmap12iter) - Iterator over all (codepoint, glyph identifier) pairs in
- [`Cmap13`](#cmap13) - [cmap Format 13](https://docs.microsoft.com/en-us/typography/opentype/spec/cmap#format-13-many-to-one-range-mappings): Many-to-one range mappings
- [`Cmap13Iter`](#cmap13iter) - Iterator over all (codepoint, glyph identifier) pairs in
- [`Cmap14`](#cmap14) - [cmap Format 14](https://docs.microsoft.com/en-us/typography/opentype/spec/cmap#format-14-unicode-variation-sequences): Unicode Variation Sequences
- [`Cmap14Iter`](#cmap14iter) - Iterator over all (codepoint, selector, mapping variant) triples
- [`Cmap2`](#cmap2) - [cmap Format 2](https://docs.microsoft.com/en-us/typography/opentype/spec/cmap#format-2-high-byte-mapping-through-table): High-byte mapping through table
- [`Cmap4`](#cmap4) - [cmap Format 4](https://docs.microsoft.com/en-us/typography/opentype/spec/cmap#format-4-segment-mapping-to-delta-values): Segment mapping to delta values
- [`Cmap4Iter`](#cmap4iter) - Iterator over all (codepoint, glyph identifier) pairs in
- [`Cmap6`](#cmap6) - [cmap Format 6](https://docs.microsoft.com/en-us/typography/opentype/spec/cmap#format-6-trimmed-table-mapping): Trimmed table mapping
- [`Cmap6Iter`](#cmap6iter) - Iterator over all (codepoint, glyph identifier) pairs in
- [`Cmap8`](#cmap8) - [cmap Format 8](https://docs.microsoft.com/en-us/typography/opentype/spec/cmap#format-8-mixed-16-bit-and-32-bit-coverage): mixed 16-bit and 32-bit coverage
- [`CmapIterLimits`](#cmapiterlimits) - Character and glyph limits for iterating format 12 and 13 subtables.
- [`ConstantMapGroup`](#constantmapgroup) - Part of [Cmap13]
- [`DefaultUvs`](#defaultuvs) - [Default UVS table](https://docs.microsoft.com/en-us/typography/opentype/spec/cmap#default-uvs-table)
- [`EncodingRecord`](#encodingrecord) - [Encoding Record](https://docs.microsoft.com/en-us/typography/opentype/spec/cmap#encoding-records-and-encodings)
- [`NonDefaultUvs`](#nondefaultuvs) - [Non-Default UVS table](https://learn.microsoft.com/en-us/typography/opentype/spec/cmap#non-default-uvs-table)
- [`SequentialMapGroup`](#sequentialmapgroup) - Used in [Cmap8] and [Cmap12]
- [`SubHeader`](#subheader) - Part of [Cmap2]
- [`UnicodeRange`](#unicoderange) - Part of [Cmap14]
- [`UvsMapping`](#uvsmapping) - Part of [Cmap14]
- [`VariationSelector`](#variationselector) - Part of [Cmap14]

**Enums**

- [`CmapSubtable`](#cmapsubtable) - The different cmap subtable formats.
- [`CmapSubtableIter`](#cmapsubtableiter) - Iterator over all (codepoint, glyph identifier) pairs in
- [`MapVariant`](#mapvariant) - Result of mapping a codepoint with a variation selector.
- [`PlatformId`](#platformid) - <https://docs.microsoft.com/en-us/typography/opentype/spec/cmap#platform-ids>

---

## read_fonts::tables::cmap::Cmap

*Struct*

[cmap](https://docs.microsoft.com/en-us/typography/opentype/spec/cmap#overview)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> u16` - Table version number (0).
- `fn num_tables(self: &Self) -> u16` - Number of encoding tables that follow.
- `fn encoding_records(self: &Self) -> &'a [EncodingRecord]`
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn num_tables_byte_range(self: &Self) -> Range<usize>`
- `fn encoding_records_byte_range(self: &Self) -> Range<usize>`
- `fn map_codepoint<impl Into<u32>>(self: &Self, codepoint: impl Trait) -> Option<GlyphId>` - Map a codepoint to a nominal glyph identifier
- `fn best_subtable(self: &Self) -> Option<(u16, EncodingRecord, CmapSubtable<'a>)>` - Returns the index, encoding record and subtable for the most
- `fn uvs_subtable(self: &Self) -> Option<(u16, Cmap14<'a>)>` - Returns the index and subtable for the first mapping capable of
- `fn subtable(self: &Self, index: u16) -> Result<CmapSubtable<'a>, ReadError>` - Returns the subtable at the given index.
- `fn closure_glyphs(self: &Self, unicodes: &IntSet<u32>, glyph_set: & mut IntSet<GlyphId>)`

**Traits:** TopLevelTable

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::cmap::Cmap0

*Struct*

[cmap Format 0](https://docs.microsoft.com/en-us/typography/opentype/spec/cmap#format-0-byte-encoding-table): Byte encoding table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format number is set to 0.
- `fn length(self: &Self) -> u16` - This is the length in bytes of the subtable.
- `fn language(self: &Self) -> u16` - For requirements on use of the language field, see “Use of
- `fn glyph_id_array(self: &Self) -> &'a [u8]` - An array that maps character codes to glyph index values.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn length_byte_range(self: &Self) -> Range<usize>`
- `fn language_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_id_array_byte_range(self: &Self) -> Range<usize>`
- `fn map_codepoint<impl Into<u32>>(self: &Self, codepoint: impl Trait) -> Option<GlyphId>`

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



## read_fonts::tables::cmap::Cmap10

*Struct*

[cmap Format 10](https://docs.microsoft.com/en-us/typography/opentype/spec/cmap#format-10-trimmed-array): Tr

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Subtable format; set to 10.
- `fn length(self: &Self) -> u32` - Byte length of this subtable (including the header)
- `fn language(self: &Self) -> u32` - For requirements on use of the language field, see “Use of
- `fn start_char_code(self: &Self) -> u32` - First character code covered
- `fn num_chars(self: &Self) -> u32` - Number of character codes covered
- `fn glyph_id_array(self: &Self) -> &'a [BigEndian<u16>]` - Array of glyph indices for the character codes covered
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn reserved_byte_range(self: &Self) -> Range<usize>`
- `fn length_byte_range(self: &Self) -> Range<usize>`
- `fn language_byte_range(self: &Self) -> Range<usize>`
- `fn start_char_code_byte_range(self: &Self) -> Range<usize>`
- `fn num_chars_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_id_array_byte_range(self: &Self) -> Range<usize>`
- `fn map_codepoint<impl Into<u32>>(self: &Self, codepoint: impl Trait) -> Option<GlyphId>`
- `fn iter(self: &Self) -> Cmap10Iter<'a>` - Returns an iterator over all (codepoint, glyph identifier) pairs

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::cmap::Cmap10Iter

*Struct*

Iterator over all (codepoint, glyph identifier) pairs in
the subtable.

**Generic Parameters:**
- 'a

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## read_fonts::tables::cmap::Cmap12

*Struct*

[cmap Format 12](https://docs.microsoft.com/en-us/typography/opentype/spec/cmap#format-12-segmented-coverage): Segmented coverage

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Subtable format; set to 12.
- `fn length(self: &Self) -> u32` - Byte length of this subtable (including the header)
- `fn language(self: &Self) -> u32` - For requirements on use of the language field, see “Use of
- `fn num_groups(self: &Self) -> u32` - Number of groupings which follow
- `fn groups(self: &Self) -> &'a [SequentialMapGroup]` - Array of SequentialMapGroup records.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn reserved_byte_range(self: &Self) -> Range<usize>`
- `fn length_byte_range(self: &Self) -> Range<usize>`
- `fn language_byte_range(self: &Self) -> Range<usize>`
- `fn num_groups_byte_range(self: &Self) -> Range<usize>`
- `fn groups_byte_range(self: &Self) -> Range<usize>`
- `fn map_codepoint<impl Into<u32>>(self: &Self, codepoint: impl Trait) -> Option<GlyphId>` - Maps a codepoint to a nominal glyph identifier.
- `fn iter(self: &Self) -> Cmap12Iter<'a>` - Returns an iterator over all (codepoint, glyph identifier) pairs
- `fn iter_with_limits(self: &Self, limits: CmapIterLimits) -> Cmap12Iter<'a>` - Returns an iterator over all (codepoint, glyph identifier) pairs

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::cmap::Cmap12Iter

*Struct*

Iterator over all (codepoint, glyph identifier) pairs in
the subtable.

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## read_fonts::tables::cmap::Cmap13

*Struct*

[cmap Format 13](https://docs.microsoft.com/en-us/typography/opentype/spec/cmap#format-13-many-to-one-range-mappings): Many-to-one range mappings

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Subtable format; set to 13.
- `fn length(self: &Self) -> u32` - Byte length of this subtable (including the header)
- `fn language(self: &Self) -> u32` - For requirements on use of the language field, see “Use of
- `fn num_groups(self: &Self) -> u32` - Number of groupings which follow
- `fn groups(self: &Self) -> &'a [ConstantMapGroup]` - Array of ConstantMapGroup records.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn reserved_byte_range(self: &Self) -> Range<usize>`
- `fn length_byte_range(self: &Self) -> Range<usize>`
- `fn language_byte_range(self: &Self) -> Range<usize>`
- `fn num_groups_byte_range(self: &Self) -> Range<usize>`
- `fn groups_byte_range(self: &Self) -> Range<usize>`
- `fn map_codepoint<impl Into<u32>>(self: &Self, codepoint: impl Trait) -> Option<GlyphId>` - Maps a codepoint to a nominal glyph identifier.
- `fn iter(self: &Self) -> Cmap13Iter<'a>` - Returns an iterator over all (codepoint, glyph identifier) pairs
- `fn iter_with_limits(self: &Self, limits: CmapIterLimits) -> Cmap13Iter<'a>` - Returns an iterator over all (codepoint, glyph identifier) pairs

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::cmap::Cmap13Iter

*Struct*

Iterator over all (codepoint, glyph identifier) pairs in
the subtable.

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## read_fonts::tables::cmap::Cmap14

*Struct*

[cmap Format 14](https://docs.microsoft.com/en-us/typography/opentype/spec/cmap#format-14-unicode-variation-sequences): Unicode Variation Sequences

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Subtable format. Set to 14.
- `fn length(self: &Self) -> u32` - Byte length of this subtable (including this header)
- `fn num_var_selector_records(self: &Self) -> u32` - Number of variation Selector Records
- `fn var_selector(self: &Self) -> &'a [VariationSelector]` - Array of VariationSelector records.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn length_byte_range(self: &Self) -> Range<usize>`
- `fn num_var_selector_records_byte_range(self: &Self) -> Range<usize>`
- `fn var_selector_byte_range(self: &Self) -> Range<usize>`
- `fn map_variant<impl Into<u32>, impl Into<u32>>(self: &Self, codepoint: impl Trait, selector: impl Trait) -> Option<MapVariant>` - Maps a codepoint and variation selector to a nominal glyph identifier.
- `fn iter(self: &Self) -> Cmap14Iter<'a>` - Returns an iterator over all (codepoint, selector, mapping variant)
- `fn closure_glyphs(self: &Self, unicodes: &IntSet<u32>, glyph_set: & mut IntSet<GlyphId>)`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::cmap::Cmap14Iter

*Struct*

Iterator over all (codepoint, selector, mapping variant) triples
in the subtable.

**Generic Parameters:**
- 'a

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## read_fonts::tables::cmap::Cmap2

*Struct*

[cmap Format 2](https://docs.microsoft.com/en-us/typography/opentype/spec/cmap#format-2-high-byte-mapping-through-table): High-byte mapping through table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format number is set to 2.
- `fn length(self: &Self) -> u16` - This is the length in bytes of the subtable.
- `fn language(self: &Self) -> u16` - For requirements on use of the language field, see “Use of
- `fn sub_header_keys(self: &Self) -> &'a [BigEndian<u16>]` - Array that maps high bytes to subHeaders: value is subHeader
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn length_byte_range(self: &Self) -> Range<usize>`
- `fn language_byte_range(self: &Self) -> Range<usize>`
- `fn sub_header_keys_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::cmap::Cmap4

*Struct*

[cmap Format 4](https://docs.microsoft.com/en-us/typography/opentype/spec/cmap#format-4-segment-mapping-to-delta-values): Segment mapping to delta values

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format number is set to 4.
- `fn length(self: &Self) -> u16` - This is the length in bytes of the subtable.
- `fn language(self: &Self) -> u16` - For requirements on use of the language field, see “Use of
- `fn seg_count_x2(self: &Self) -> u16` - 2 × segCount.
- `fn search_range(self: &Self) -> u16` - Maximum power of 2 less than or equal to segCount, times 2
- `fn entry_selector(self: &Self) -> u16` - Log2 of the maximum power of 2 less than or equal to numTables
- `fn range_shift(self: &Self) -> u16` - segCount times 2, minus searchRange ((segCount * 2) -
- `fn end_code(self: &Self) -> &'a [BigEndian<u16>]` - End characterCode for each segment, last=0xFFFF.
- `fn start_code(self: &Self) -> &'a [BigEndian<u16>]` - Start character code for each segment.
- `fn id_delta(self: &Self) -> &'a [BigEndian<i16>]` - Delta for all character codes in segment.
- `fn id_range_offsets(self: &Self) -> &'a [BigEndian<u16>]` - Offsets into glyphIdArray or 0
- `fn glyph_id_array(self: &Self) -> &'a [BigEndian<u16>]` - Glyph index array (arbitrary length)
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn length_byte_range(self: &Self) -> Range<usize>`
- `fn language_byte_range(self: &Self) -> Range<usize>`
- `fn seg_count_x2_byte_range(self: &Self) -> Range<usize>`
- `fn search_range_byte_range(self: &Self) -> Range<usize>`
- `fn entry_selector_byte_range(self: &Self) -> Range<usize>`
- `fn range_shift_byte_range(self: &Self) -> Range<usize>`
- `fn end_code_byte_range(self: &Self) -> Range<usize>`
- `fn reserved_pad_byte_range(self: &Self) -> Range<usize>`
- `fn start_code_byte_range(self: &Self) -> Range<usize>`
- `fn id_delta_byte_range(self: &Self) -> Range<usize>`
- `fn id_range_offsets_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_id_array_byte_range(self: &Self) -> Range<usize>`
- `fn map_codepoint<impl Into<u32>>(self: &Self, codepoint: impl Trait) -> Option<GlyphId>` - Maps a codepoint to a nominal glyph identifier.
- `fn iter(self: &Self) -> Cmap4Iter<'a>` - Returns an iterator over all (codepoint, glyph identifier) pairs

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::cmap::Cmap4Iter

*Struct*

Iterator over all (codepoint, glyph identifier) pairs in
the subtable.

**Generic Parameters:**
- 'a

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## read_fonts::tables::cmap::Cmap6

*Struct*

[cmap Format 6](https://docs.microsoft.com/en-us/typography/opentype/spec/cmap#format-6-trimmed-table-mapping): Trimmed table mapping

**Generic Parameters:**
- 'a

**Methods:**

- `fn map_codepoint<impl Into<u32>>(self: &Self, codepoint: impl Trait) -> Option<GlyphId>`
- `fn iter(self: &Self) -> Cmap6Iter<'a>` - Returns an iterator over all (codepoint, glyph identifier) pairs
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format number is set to 6.
- `fn length(self: &Self) -> u16` - This is the length in bytes of the subtable.
- `fn language(self: &Self) -> u16` - For requirements on use of the language field, see “Use of
- `fn first_code(self: &Self) -> u16` - First character code of subrange.
- `fn entry_count(self: &Self) -> u16` - Number of character codes in subrange.
- `fn glyph_id_array(self: &Self) -> &'a [BigEndian<u16>]` - Array of glyph index values for character codes in the range.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn length_byte_range(self: &Self) -> Range<usize>`
- `fn language_byte_range(self: &Self) -> Range<usize>`
- `fn first_code_byte_range(self: &Self) -> Range<usize>`
- `fn entry_count_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_id_array_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::cmap::Cmap6Iter

*Struct*

Iterator over all (codepoint, glyph identifier) pairs in
the subtable.

**Generic Parameters:**
- 'a

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## read_fonts::tables::cmap::Cmap8

*Struct*

[cmap Format 8](https://docs.microsoft.com/en-us/typography/opentype/spec/cmap#format-8-mixed-16-bit-and-32-bit-coverage): mixed 16-bit and 32-bit coverage

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Subtable format; set to 8.
- `fn length(self: &Self) -> u32` - Byte length of this subtable (including the header)
- `fn language(self: &Self) -> u32` - For requirements on use of the language field, see “Use of
- `fn is32(self: &Self) -> &'a [u8]` - Tightly packed array of bits (8K bytes total) indicating
- `fn num_groups(self: &Self) -> u32` - Number of groupings which follow
- `fn groups(self: &Self) -> &'a [SequentialMapGroup]` - Array of SequentialMapGroup records.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn reserved_byte_range(self: &Self) -> Range<usize>`
- `fn length_byte_range(self: &Self) -> Range<usize>`
- `fn language_byte_range(self: &Self) -> Range<usize>`
- `fn is32_byte_range(self: &Self) -> Range<usize>`
- `fn num_groups_byte_range(self: &Self) -> Range<usize>`
- `fn groups_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::cmap::CmapIterLimits

*Struct*

Character and glyph limits for iterating format 12 and 13 subtables.

**Fields:**
- `max_char: u32` - The maximum valid character.
- `glyph_count: u32` - The number of glyphs in the font.

**Methods:**

- `fn default_for_font(font: &FontRef) -> Self` - Returns the default limits for the given font.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::cmap::CmapSubtable

*Enum*

The different cmap subtable formats.

**Generic Parameters:**
- 'a

**Variants:**
- `Format0(Cmap0<'a>)`
- `Format2(Cmap2<'a>)`
- `Format4(Cmap4<'a>)`
- `Format6(Cmap6<'a>)`
- `Format8(Cmap8<'a>)`
- `Format10(Cmap10<'a>)`
- `Format12(Cmap12<'a>)`
- `Format13(Cmap13<'a>)`
- `Format14(Cmap14<'a>)`

**Methods:**

- `fn language(self: &Self) -> u32`
- `fn map_codepoint<impl Into<u32>>(self: &Self, codepoint: impl Trait) -> Option<GlyphId>` - Attempts to map the given codepoint to a nominal glyph identifier using
- `fn iter(self: &Self) -> CmapSubtableIter<'a>` - Returns an iterator over all (codepoint, glyph identifier) pairs
- `fn iter_with_limits(self: &Self, limits: CmapIterLimits) -> CmapSubtableIter<'a>` - Returns an iterator over all (codepoint, glyph identifier) pairs
- `fn offset_data(self: &Self) -> FontData<'a>` - Return the `FontData` used to resolve offsets for this table.
- `fn format(self: &Self) -> u16` - Format number is set to 0.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::cmap::CmapSubtableIter

*Enum*

Iterator over all (codepoint, glyph identifier) pairs in
the subtable.

**Generic Parameters:**
- 'a

**Variants:**
- `None`
- `Format4(Cmap4Iter<'a>)`
- `Format6(Cmap6Iter<'a>)`
- `Format10(Cmap10Iter<'a>)`
- `Format12(Cmap12Iter<'a>)`
- `Format13(Cmap13Iter<'a>)`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## read_fonts::tables::cmap::ConstantMapGroup

*Struct*

Part of [Cmap13]

**Fields:**
- `start_char_code: BigEndian<u32>` - First character code in this group
- `end_char_code: BigEndian<u32>` - Last character code in this group
- `glyph_id: BigEndian<u32>` - Glyph index to be used for all the characters in the group’s

**Methods:**

- `fn start_char_code(self: &Self) -> u32` - First character code in this group
- `fn end_char_code(self: &Self) -> u32` - Last character code in this group
- `fn glyph_id(self: &Self) -> u32` - Glyph index to be used for all the characters in the group’s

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



## read_fonts::tables::cmap::DefaultUvs

*Struct*

[Default UVS table](https://docs.microsoft.com/en-us/typography/opentype/spec/cmap#default-uvs-table)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn num_unicode_value_ranges(self: &Self) -> u32` - Number of Unicode character ranges.
- `fn ranges(self: &Self) -> &'a [UnicodeRange]` - Array of UnicodeRange records.
- `fn num_unicode_value_ranges_byte_range(self: &Self) -> Range<usize>`
- `fn ranges_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::cmap::EncodingRecord

*Struct*

[Encoding Record](https://docs.microsoft.com/en-us/typography/opentype/spec/cmap#encoding-records-and-encodings)

**Fields:**
- `platform_id: BigEndian<PlatformId>` - Platform ID.
- `encoding_id: BigEndian<u16>` - Platform-specific encoding ID.
- `subtable_offset: BigEndian<Offset32>` - Byte offset from beginning of the [`Cmap`] table to the subtable for this

**Methods:**

- `fn platform_id(self: &Self) -> PlatformId` - Platform ID.
- `fn encoding_id(self: &Self) -> u16` - Platform-specific encoding ID.
- `fn subtable_offset(self: &Self) -> Offset32` - Byte offset from beginning of the [`Cmap`] table to the subtable for this
- `fn subtable<'a>(self: &Self, data: FontData<'a>) -> Result<CmapSubtable<'a>, ReadError>` - Byte offset from beginning of the [`Cmap`] table to the subtable for this
- `fn is_symbol(self: &Self) -> bool`
- `fn is_mac_roman(self: &Self) -> bool`

**Traits:** Copy, Zeroable, AnyBitPattern, FixedSize

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::tables::cmap::MapVariant

*Enum*

Result of mapping a codepoint with a variation selector.

**Variants:**
- `UseDefault` - The variation selector should be ignored and the default mapping
- `Variant(GlyphId)` - The variant glyph mapped by a codepoint and associated variation

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::tables::cmap::NonDefaultUvs

*Struct*

[Non-Default UVS table](https://learn.microsoft.com/en-us/typography/opentype/spec/cmap#non-default-uvs-table)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn num_uvs_mappings(self: &Self) -> u32`
- `fn uvs_mapping(self: &Self) -> &'a [UvsMapping]`
- `fn num_uvs_mappings_byte_range(self: &Self) -> Range<usize>`
- `fn uvs_mapping_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::cmap::PlatformId

*Enum*

<https://docs.microsoft.com/en-us/typography/opentype/spec/cmap#platform-ids>

**Variants:**
- `Unicode`
- `Macintosh`
- `ISO`
- `Windows`
- `Custom`

**Methods:**

- `fn new(raw: u16) -> Self` - Create from a raw scalar.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Scalar**
  - `fn to_raw(self: Self) -> <Self as >::Raw`
  - `fn from_raw(raw: <Self as >::Raw) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## read_fonts::tables::cmap::SequentialMapGroup

*Struct*

Used in [Cmap8] and [Cmap12]

**Fields:**
- `start_char_code: BigEndian<u32>` - First character code in this group; note that if this group is
- `end_char_code: BigEndian<u32>` - Last character code in this group; same condition as listed
- `start_glyph_id: BigEndian<u32>` - Glyph index corresponding to the starting character code

**Methods:**

- `fn start_char_code(self: &Self) -> u32` - First character code in this group; note that if this group is
- `fn end_char_code(self: &Self) -> u32` - Last character code in this group; same condition as listed
- `fn start_glyph_id(self: &Self) -> u32` - Glyph index corresponding to the starting character code

**Traits:** Eq, Zeroable, AnyBitPattern, FixedSize, Copy

**Trait Implementations:**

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
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## read_fonts::tables::cmap::SubHeader

*Struct*

Part of [Cmap2]

**Fields:**
- `first_code: BigEndian<u16>` - First valid low byte for this SubHeader.
- `entry_count: BigEndian<u16>` - Number of valid low bytes for this SubHeader.
- `id_delta: BigEndian<i16>` - See text below.
- `id_range_offset: BigEndian<u16>` - See text below.

**Methods:**

- `fn first_code(self: &Self) -> u16` - First valid low byte for this SubHeader.
- `fn entry_count(self: &Self) -> u16` - Number of valid low bytes for this SubHeader.
- `fn id_delta(self: &Self) -> i16` - See text below.
- `fn id_range_offset(self: &Self) -> u16` - See text below.

**Traits:** Zeroable, AnyBitPattern, FixedSize, Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## read_fonts::tables::cmap::UnicodeRange

*Struct*

Part of [Cmap14]

**Fields:**
- `start_unicode_value: BigEndian<Uint24>` - First value in this range
- `additional_count: u8` - Number of additional values in this range

**Methods:**

- `fn start_unicode_value(self: &Self) -> Uint24` - First value in this range
- `fn additional_count(self: &Self) -> u8` - Number of additional values in this range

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



## read_fonts::tables::cmap::UvsMapping

*Struct*

Part of [Cmap14]

**Fields:**
- `unicode_value: BigEndian<Uint24>` - Base Unicode value of the UVS
- `glyph_id: BigEndian<u16>` - Glyph ID of the UVS

**Methods:**

- `fn unicode_value(self: &Self) -> Uint24` - Base Unicode value of the UVS
- `fn glyph_id(self: &Self) -> u16` - Glyph ID of the UVS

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



## read_fonts::tables::cmap::VariationSelector

*Struct*

Part of [Cmap14]

**Fields:**
- `var_selector: BigEndian<Uint24>` - Variation selector
- `default_uvs_offset: BigEndian<Nullable<Offset32>>` - Offset from the start of the [`Cmap14`] subtable to Default UVS
- `non_default_uvs_offset: BigEndian<Nullable<Offset32>>` - Offset from the start of the [`Cmap14`] subtable to Non-Default

**Methods:**

- `fn var_selector(self: &Self) -> Uint24` - Variation selector
- `fn default_uvs_offset(self: &Self) -> Nullable<Offset32>` - Offset from the start of the [`Cmap14`] subtable to Default UVS
- `fn default_uvs<'a>(self: &Self, data: FontData<'a>) -> Option<Result<DefaultUvs<'a>, ReadError>>` - Offset from the start of the [`Cmap14`] subtable to Default UVS
- `fn non_default_uvs_offset(self: &Self) -> Nullable<Offset32>` - Offset from the start of the [`Cmap14`] subtable to Non-Default
- `fn non_default_uvs<'a>(self: &Self, data: FontData<'a>) -> Option<Result<NonDefaultUvs<'a>, ReadError>>` - Offset from the start of the [`Cmap14`] subtable to Non-Default

**Traits:** AnyBitPattern, FixedSize, Copy, Zeroable

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



