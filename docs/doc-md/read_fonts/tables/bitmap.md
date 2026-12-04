**read_fonts > tables > bitmap**

# Module: tables::bitmap

## Contents

**Structs**

- [`BdtComponent`](#bdtcomponent) - [EbdtComponent](https://learn.microsoft.com/en-us/typography/opentype/spec/ebdt#ebdtcomponent-record) record.
- [`BigGlyphMetrics`](#bigglyphmetrics) - [BigGlyphMetrics](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc#bigglyphmetrics) record.
- [`BitmapData`](#bitmapdata)
- [`BitmapFlags`](#bitmapflags) - [Bitmap flags](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc#bitmap-flags).
- [`BitmapLocation`](#bitmaplocation)
- [`BitmapSize`](#bitmapsize) - [BitmapSize](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc#bitmapsize-record) record.
- [`GlyphIdOffsetPair`](#glyphidoffsetpair) - [GlyphIdOffsetPair](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc#glyphidoffsetpair-record) record.
- [`IndexSubtable1`](#indexsubtable1) - [IndexSubTable1](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc#indexsubtable1-variable-metrics-glyphs-with-4-byte-offsets): variable-metrics glyphs with 4-byte offsets.
- [`IndexSubtable2`](#indexsubtable2) - [IndexSubTable2](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc#indexsubtable2-all-glyphs-have-identical-metrics): all glyphs have identical metrics.
- [`IndexSubtable3`](#indexsubtable3) - [IndexSubTable3](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc#indexsubtable3-variable-metrics-glyphs-with-2-byte-offsets): variable-metrics glyphs with 2-byte offsets.
- [`IndexSubtable4`](#indexsubtable4) - [IndexSubTable4](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc#indexsubtable3-variable-metrics-glyphs-with-2-byte-offsets): variable-metrics glyphs with sparse glyph codes.
- [`IndexSubtable5`](#indexsubtable5) - [IndexSubTable5](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc#indexsubtable5-constant-metrics-glyphs-with-sparse-glyph-codes): constant-metrics glyphs with sparse glyph codes
- [`IndexSubtableList`](#indexsubtablelist) - [IndexSubtableList](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc#indexsubtablelist) table.
- [`IndexSubtableRecord`](#indexsubtablerecord)
- [`SbitLineMetrics`](#sbitlinemetrics) - [SbitLineMetrics](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc#sbitlinemetrics-record) record.
- [`SmallGlyphMetrics`](#smallglyphmetrics) - [SmallGlyphMetrics](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc#smallglyphmetrics) record.

**Enums**

- [`BitmapContent`](#bitmapcontent)
- [`BitmapDataFormat`](#bitmapdataformat)
- [`BitmapMetrics`](#bitmapmetrics)
- [`IndexSubtable`](#indexsubtable) - [IndexSubtables](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc#indexsubtables) format type.

---

## read_fonts::tables::bitmap::BdtComponent

*Struct*

[EbdtComponent](https://learn.microsoft.com/en-us/typography/opentype/spec/ebdt#ebdtcomponent-record) record.

**Fields:**
- `glyph_id: BigEndian<GlyphId16>` - Component glyph ID.
- `x_offset: BigEndian<i8>` - Position of component left.
- `y_offset: BigEndian<i8>` - Position of component top.

**Methods:**

- `fn glyph_id(self: &Self) -> GlyphId16` - Component glyph ID.
- `fn x_offset(self: &Self) -> i8` - Position of component left.
- `fn y_offset(self: &Self) -> i8` - Position of component top.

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



## read_fonts::tables::bitmap::BigGlyphMetrics

*Struct*

[BigGlyphMetrics](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc#bigglyphmetrics) record.

**Fields:**
- `height: u8` - Number of rows of data.
- `width: u8` - Number of columns of data.
- `hori_bearing_x: BigEndian<i8>` - Distance in pixels from the horizontal origin to the left edge of the bitmap.
- `hori_bearing_y: BigEndian<i8>` - Distance in pixels from the horizontal origin to the top edge of the bitmap.
- `hori_advance: u8` - Horizontal advance width in pixels.
- `vert_bearing_x: BigEndian<i8>` - Distance in pixels from the vertical origin to the left edge of the bitmap.
- `vert_bearing_y: BigEndian<i8>` - Distance in pixels from the vertical origin to the top edge of the bitmap.
- `vert_advance: u8` - Vertical advance width in pixels.

**Methods:**

- `fn height(self: &Self) -> u8` - Number of rows of data.
- `fn width(self: &Self) -> u8` - Number of columns of data.
- `fn hori_bearing_x(self: &Self) -> i8` - Distance in pixels from the horizontal origin to the left edge of the bitmap.
- `fn hori_bearing_y(self: &Self) -> i8` - Distance in pixels from the horizontal origin to the top edge of the bitmap.
- `fn hori_advance(self: &Self) -> u8` - Horizontal advance width in pixels.
- `fn vert_bearing_x(self: &Self) -> i8` - Distance in pixels from the vertical origin to the left edge of the bitmap.
- `fn vert_bearing_y(self: &Self) -> i8` - Distance in pixels from the vertical origin to the top edge of the bitmap.
- `fn vert_advance(self: &Self) -> u8` - Vertical advance width in pixels.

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



## read_fonts::tables::bitmap::BitmapContent

*Enum*

**Generic Parameters:**
- 'a

**Variants:**
- `Data(BitmapDataFormat, &'a [u8])`
- `Composite(&'a [BdtComponent])`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::bitmap::BitmapData

*Struct*

**Generic Parameters:**
- 'a

**Fields:**
- `metrics: BitmapMetrics`
- `content: BitmapContent<'a>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::bitmap::BitmapDataFormat

*Enum*

**Variants:**
- `BitAligned` - The full bitmap is tightly packed according to the bit depth.
- `ByteAligned` - Each row of the data is aligned to a byte boundary.
- `Png`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::tables::bitmap::BitmapFlags

*Struct*

[Bitmap flags](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc#bitmap-flags).

**Methods:**

- `fn empty() -> Self` - Returns an empty set of flags.
- `fn all() -> Self` - Returns the set containing all flags.
- `fn bits(self: &Self) -> u8` - Returns the raw value of the flags currently stored.
- `fn from_bits(bits: u8) -> Option<Self>` - Convert from underlying bit representation, unless that
- `fn from_bits_truncate(bits: u8) -> Self` - Convert from underlying bit representation, dropping any bits
- `fn is_empty(self: &Self) -> bool` - Returns `true` if no flags are currently stored.
- `fn intersects(self: &Self, other: Self) -> bool` - Returns `true` if there are flags common to both `self` and `other`.
- `fn contains(self: &Self, other: Self) -> bool` - Returns `true` if all of the flags in `other` are contained within `self`.
- `fn insert(self: & mut Self, other: Self)` - Inserts the specified flags in-place.
- `fn remove(self: & mut Self, other: Self)` - Removes the specified flags in-place.
- `fn toggle(self: & mut Self, other: Self)` - Toggles the specified flags in-place.
- `fn intersection(self: Self, other: Self) -> Self` - Returns the intersection between the flags in `self` and
- `fn union(self: Self, other: Self) -> Self` - Returns the union of between the flags in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - Returns the difference between the flags in `self` and `other`.

**Traits:** AnyBitPattern, Copy, Eq, Zeroable

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - Returns the intersection between the two sets of flags.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - Disables all flags disabled in the set.
- **Scalar**
  - `fn to_raw(self: Self) -> <Self as >::Raw`
  - `fn from_raw(raw: <Self as >::Raw) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - Returns the left flags, but with all the right flags toggled.
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - Toggles the set of flags.
- **Not**
  - `fn not(self: Self) -> Self` - Returns the complement of this set of flags.
- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **BitOr**
  - `fn bitor(self: Self, other: BitmapFlags) -> Self` - Returns the union of the two sets of flags.
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - Adds the set of flags.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - Returns the set difference of the two sets of flags.
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - Disables all flags enabled in the set.
- **Binary**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Octal**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



## read_fonts::tables::bitmap::BitmapLocation

*Struct*

**Fields:**
- `format: u16` - Format of EBDT/CBDT image data.
- `data_offset: usize` - Offset in bytes from the start of the EBDT/CBDT table.
- `data_size: usize` - Size of the image data in bytes.
- `bit_depth: u8` - Bit depth from the associated size. Required for computing image data
- `metrics: Option<BigGlyphMetrics>` - Full metrics, if present in the EBLC/CBLC table.

**Methods:**

- `fn is_empty(self: &Self) -> bool` - Returns true if the location references an empty bitmap glyph such as

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::bitmap::BitmapMetrics

*Enum*

**Variants:**
- `Small(SmallGlyphMetrics)`
- `Big(BigGlyphMetrics)`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::bitmap::BitmapSize

*Struct*

[BitmapSize](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc#bitmapsize-record) record.

**Fields:**
- `index_subtable_list_offset: BigEndian<u32>` - Offset to IndexSubtableList, from beginning of EBLC/CBLC.
- `index_subtable_list_size: BigEndian<u32>` - Total size in bytes of the IndexSubtableList including its array of IndexSubtables.
- `number_of_index_subtables: BigEndian<u32>` - Number of IndexSubtables in the IndexSubtableList.
- `color_ref: BigEndian<u32>` - Not used; set to 0.
- `hori: SbitLineMetrics` - Line metrics for text rendered horizontally.
- `vert: SbitLineMetrics` - Line metrics for text rendered vertically.
- `start_glyph_index: BigEndian<GlyphId16>` - Lowest glyph index for this size.
- `end_glyph_index: BigEndian<GlyphId16>` - Highest glyph index for this size.
- `ppem_x: u8` - Horizontal pixels per em.
- `ppem_y: u8` - Vertical pixels per em.
- `bit_depth: u8` - The Microsoft rasterizer v.1.7 or greater supports the following
- `flags: BigEndian<BitmapFlags>` - Vertical or horizontal.

**Methods:**

- `fn index_subtable_list_offset(self: &Self) -> u32` - Offset to IndexSubtableList, from beginning of EBLC/CBLC.
- `fn index_subtable_list_size(self: &Self) -> u32` - Total size in bytes of the IndexSubtableList including its array of IndexSubtables.
- `fn number_of_index_subtables(self: &Self) -> u32` - Number of IndexSubtables in the IndexSubtableList.
- `fn color_ref(self: &Self) -> u32` - Not used; set to 0.
- `fn hori(self: &Self) -> &SbitLineMetrics` - Line metrics for text rendered horizontally.
- `fn vert(self: &Self) -> &SbitLineMetrics` - Line metrics for text rendered vertically.
- `fn start_glyph_index(self: &Self) -> GlyphId16` - Lowest glyph index for this size.
- `fn end_glyph_index(self: &Self) -> GlyphId16` - Highest glyph index for this size.
- `fn ppem_x(self: &Self) -> u8` - Horizontal pixels per em.
- `fn ppem_y(self: &Self) -> u8` - Vertical pixels per em.
- `fn bit_depth(self: &Self) -> u8` - The Microsoft rasterizer v.1.7 or greater supports the following
- `fn flags(self: &Self) -> BitmapFlags` - Vertical or horizontal.
- `fn location(self: &Self, offset_data: FontData, glyph_id: GlyphId) -> Result<BitmapLocation, ReadError>` - Returns the bitmap location information for the given glyph.
- `fn index_subtable_list<'a>(self: &Self, offset_data: FontData<'a>) -> Result<IndexSubtableList<'a>, ReadError>` - Returns the [IndexSubtableList] associated with this size.

**Traits:** AnyBitPattern, FixedSize, Copy, Eq, Zeroable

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



## read_fonts::tables::bitmap::GlyphIdOffsetPair

*Struct*

[GlyphIdOffsetPair](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc#glyphidoffsetpair-record) record.

**Fields:**
- `glyph_id: BigEndian<GlyphId16>` - Glyph ID of glyph present.
- `sbit_offset: BigEndian<u16>` - Location in EBDT.

**Methods:**

- `fn glyph_id(self: &Self) -> GlyphId16` - Glyph ID of glyph present.
- `fn sbit_offset(self: &Self) -> u16` - Location in EBDT.

**Traits:** Eq, Zeroable, AnyBitPattern, FixedSize, Copy

**Trait Implementations:**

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
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::bitmap::IndexSubtable

*Enum*

[IndexSubtables](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc#indexsubtables) format type.

**Generic Parameters:**
- 'a

**Variants:**
- `Format1(IndexSubtable1<'a>)`
- `Format2(IndexSubtable2<'a>)`
- `Format3(IndexSubtable3<'a>)`
- `Format4(IndexSubtable4<'a>)`
- `Format5(IndexSubtable5<'a>)`

**Methods:**

- `fn offset_data(self: &Self) -> FontData<'a>` - Return the `FontData` used to resolve offsets for this table.
- `fn index_format(self: &Self) -> u16` - Format of this IndexSubTable.
- `fn image_format(self: &Self) -> u16` - Format of EBDT image data.
- `fn image_data_offset(self: &Self) -> u32` - Offset to image data in EBDT table.

**Traits:** ReadArgs

**Trait Implementations:**

- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &<Self as >::Args) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::bitmap::IndexSubtable1

*Struct*

[IndexSubTable1](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc#indexsubtable1-variable-metrics-glyphs-with-4-byte-offsets): variable-metrics glyphs with 4-byte offsets.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn index_format(self: &Self) -> u16` - Format of this IndexSubTable.
- `fn image_format(self: &Self) -> u16` - Format of EBDT image data.
- `fn image_data_offset(self: &Self) -> u32` - Offset to image data in EBDT table.
- `fn sbit_offsets(self: &Self) -> &'a [BigEndian<u32>]`
- `fn index_format_byte_range(self: &Self) -> Range<usize>`
- `fn image_format_byte_range(self: &Self) -> Range<usize>`
- `fn image_data_offset_byte_range(self: &Self) -> Range<usize>`
- `fn sbit_offsets_byte_range(self: &Self) -> Range<usize>`
- `fn read(data: FontData<'a>, last_glyph_index: GlyphId16, first_glyph_index: GlyphId16) -> Result<Self, ReadError>` - A constructor that requires additional arguments.

**Traits:** ReadArgs

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`
- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &(GlyphId16, GlyphId16)) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::bitmap::IndexSubtable2

*Struct*

[IndexSubTable2](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc#indexsubtable2-all-glyphs-have-identical-metrics): all glyphs have identical metrics.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn index_format(self: &Self) -> u16` - Format of this IndexSubTable.
- `fn image_format(self: &Self) -> u16` - Format of EBDT image data.
- `fn image_data_offset(self: &Self) -> u32` - Offset to image data in EBDT table.
- `fn image_size(self: &Self) -> u32` - All the glyphs are of the same size.
- `fn big_metrics(self: &Self) -> &'a [BigGlyphMetrics]` - All glyphs have the same metrics; glyph data may be compressed, byte-aligned, or bit-aligned.
- `fn index_format_byte_range(self: &Self) -> Range<usize>`
- `fn image_format_byte_range(self: &Self) -> Range<usize>`
- `fn image_data_offset_byte_range(self: &Self) -> Range<usize>`
- `fn image_size_byte_range(self: &Self) -> Range<usize>`
- `fn big_metrics_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::bitmap::IndexSubtable3

*Struct*

[IndexSubTable3](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc#indexsubtable3-variable-metrics-glyphs-with-2-byte-offsets): variable-metrics glyphs with 2-byte offsets.

**Generic Parameters:**
- 'a

**Methods:**

- `fn read(data: FontData<'a>, last_glyph_index: GlyphId16, first_glyph_index: GlyphId16) -> Result<Self, ReadError>` - A constructor that requires additional arguments.
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn index_format(self: &Self) -> u16` - Format of this IndexSubTable.
- `fn image_format(self: &Self) -> u16` - Format of EBDT image data.
- `fn image_data_offset(self: &Self) -> u32` - Offset to image data in EBDT table.
- `fn sbit_offsets(self: &Self) -> &'a [BigEndian<u16>]`
- `fn index_format_byte_range(self: &Self) -> Range<usize>`
- `fn image_format_byte_range(self: &Self) -> Range<usize>`
- `fn image_data_offset_byte_range(self: &Self) -> Range<usize>`
- `fn sbit_offsets_byte_range(self: &Self) -> Range<usize>`

**Traits:** ReadArgs

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &(GlyphId16, GlyphId16)) -> Result<Self, ReadError>`



## read_fonts::tables::bitmap::IndexSubtable4

*Struct*

[IndexSubTable4](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc#indexsubtable3-variable-metrics-glyphs-with-2-byte-offsets): variable-metrics glyphs with sparse glyph codes.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn index_format(self: &Self) -> u16` - Format of this IndexSubTable.
- `fn image_format(self: &Self) -> u16` - Format of EBDT image data.
- `fn image_data_offset(self: &Self) -> u32` - Offset to image data in EBDT table.
- `fn num_glyphs(self: &Self) -> u32` - Array length.
- `fn glyph_array(self: &Self) -> &'a [GlyphIdOffsetPair]` - One per glyph.
- `fn index_format_byte_range(self: &Self) -> Range<usize>`
- `fn image_format_byte_range(self: &Self) -> Range<usize>`
- `fn image_data_offset_byte_range(self: &Self) -> Range<usize>`
- `fn num_glyphs_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_array_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::bitmap::IndexSubtable5

*Struct*

[IndexSubTable5](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc#indexsubtable5-constant-metrics-glyphs-with-sparse-glyph-codes): constant-metrics glyphs with sparse glyph codes

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn index_format(self: &Self) -> u16` - Format of this IndexSubTable.
- `fn image_format(self: &Self) -> u16` - Format of EBDT image data.
- `fn image_data_offset(self: &Self) -> u32` - Offset to image data in EBDT table.
- `fn image_size(self: &Self) -> u32` - All glyphs have the same data size.
- `fn big_metrics(self: &Self) -> &'a [BigGlyphMetrics]` - All glyphs have the same metrics.
- `fn num_glyphs(self: &Self) -> u32` - Array length.
- `fn glyph_array(self: &Self) -> &'a [BigEndian<GlyphId16>]` - One per glyph, sorted by glyhph ID.
- `fn index_format_byte_range(self: &Self) -> Range<usize>`
- `fn image_format_byte_range(self: &Self) -> Range<usize>`
- `fn image_data_offset_byte_range(self: &Self) -> Range<usize>`
- `fn image_size_byte_range(self: &Self) -> Range<usize>`
- `fn big_metrics_byte_range(self: &Self) -> Range<usize>`
- `fn num_glyphs_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_array_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::bitmap::IndexSubtableList

*Struct*

[IndexSubtableList](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc#indexsubtablelist) table.

**Generic Parameters:**
- 'a

**Methods:**

- `fn read(data: FontData<'a>, number_of_index_subtables: u32) -> Result<Self, ReadError>` - A constructor that requires additional arguments.
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn index_subtable_records(self: &Self) -> &'a [IndexSubtableRecord]` - Array of IndexSubtableRecords.
- `fn index_subtable_records_byte_range(self: &Self) -> Range<usize>`

**Traits:** ReadArgs

**Trait Implementations:**

- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &u32) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::bitmap::IndexSubtableRecord

*Struct*

**Fields:**
- `first_glyph_index: BigEndian<GlyphId16>` - First glyph ID of this range.
- `last_glyph_index: BigEndian<GlyphId16>` - Last glyph ID of this range (inclusive).
- `index_subtable_offset: BigEndian<Offset32>` - Offset to an IndexSubtable from the start of the IndexSubtableList.

**Methods:**

- `fn first_glyph_index(self: &Self) -> GlyphId16` - First glyph ID of this range.
- `fn last_glyph_index(self: &Self) -> GlyphId16` - Last glyph ID of this range (inclusive).
- `fn index_subtable_offset(self: &Self) -> Offset32` - Offset to an IndexSubtable from the start of the IndexSubtableList.
- `fn index_subtable<'a>(self: &Self, data: FontData<'a>) -> Result<IndexSubtable<'a>, ReadError>` - Offset to an IndexSubtable from the start of the IndexSubtableList.

**Traits:** Zeroable, AnyBitPattern, FixedSize, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::bitmap::SbitLineMetrics

*Struct*

[SbitLineMetrics](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc#sbitlinemetrics-record) record.

**Fields:**
- `ascender: BigEndian<i8>`
- `descender: BigEndian<i8>`
- `width_max: u8`
- `caret_slope_numerator: BigEndian<i8>`
- `caret_slope_denominator: u8`
- `caret_offset: BigEndian<i8>`
- `min_origin_sb: BigEndian<i8>`
- `min_advance_sb: BigEndian<i8>`
- `max_before_bl: BigEndian<i8>`
- `min_after_bl: BigEndian<i8>`
- `pad1: BigEndian<i8>`
- `pad2: BigEndian<i8>`

**Methods:**

- `fn ascender(self: &Self) -> i8`
- `fn descender(self: &Self) -> i8`
- `fn width_max(self: &Self) -> u8`
- `fn caret_slope_numerator(self: &Self) -> i8`
- `fn caret_slope_denominator(self: &Self) -> u8`
- `fn caret_offset(self: &Self) -> i8`
- `fn min_origin_sb(self: &Self) -> i8`
- `fn min_advance_sb(self: &Self) -> i8`
- `fn max_before_bl(self: &Self) -> i8`
- `fn min_after_bl(self: &Self) -> i8`
- `fn pad1(self: &Self) -> i8`
- `fn pad2(self: &Self) -> i8`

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



## read_fonts::tables::bitmap::SmallGlyphMetrics

*Struct*

[SmallGlyphMetrics](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc#smallglyphmetrics) record.

**Fields:**
- `height: u8` - Number of rows of data.
- `width: u8` - Number of columns of data.
- `bearing_x: BigEndian<i8>` - Distance in pixels from the horizontal origin to the left edge of the bitmap (for horizontal text); or distance in pixels from the vertical origin to the top edge of the bitmap (for vertical text).
- `bearing_y: BigEndian<i8>` - Distance in pixels from the horizontal origin to the top edge of the bitmap (for horizontal text); or distance in pixels from the vertical origin to the left edge of the bitmap (for vertical text).
- `advance: u8` - Horizontal or vertical advance width in pixels.

**Methods:**

- `fn height(self: &Self) -> u8` - Number of rows of data.
- `fn width(self: &Self) -> u8` - Number of columns of data.
- `fn bearing_x(self: &Self) -> i8` - Distance in pixels from the horizontal origin to the left edge of the bitmap (for horizontal text); or distance in pixels from the vertical origin to the top edge of the bitmap (for vertical text).
- `fn bearing_y(self: &Self) -> i8` - Distance in pixels from the horizontal origin to the top edge of the bitmap (for horizontal text); or distance in pixels from the vertical origin to the left edge of the bitmap (for vertical text).
- `fn advance(self: &Self) -> u8` - Horizontal or vertical advance width in pixels.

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



