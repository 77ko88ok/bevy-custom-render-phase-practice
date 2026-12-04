**read_fonts > tables > gdef**

# Module: tables::gdef

## Contents

**Structs**

- [`AttachList`](#attachlist) - [Attachment Point List Table](https://docs.microsoft.com/en-us/typography/opentype/spec/gdef#attachment-point-list-table)
- [`AttachPoint`](#attachpoint) - Part of [AttachList]
- [`CaretValueFormat1`](#caretvalueformat1) - [CaretValue Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/gdef#caretvalue-format-1)
- [`CaretValueFormat2`](#caretvalueformat2) - [CaretValue Format 2](https://docs.microsoft.com/en-us/typography/opentype/spec/gdef#caretvalue-format-2)
- [`CaretValueFormat3`](#caretvalueformat3) - [CaretValue Format 3](https://docs.microsoft.com/en-us/typography/opentype/spec/gdef#caretvalue-format-3)
- [`Gdef`](#gdef) - [GDEF](https://docs.microsoft.com/en-us/typography/opentype/spec/gdef#gdef-header) 1.0
- [`LigCaretList`](#ligcaretlist) - [Ligature Caret List Table](https://docs.microsoft.com/en-us/typography/opentype/spec/gdef#ligature-caret-list-table)
- [`LigGlyph`](#ligglyph) - [Ligature Glyph Table](https://docs.microsoft.com/en-us/typography/opentype/spec/gdef#ligature-glyph-table)
- [`MarkGlyphSets`](#markglyphsets) - [Mark Glyph Sets Table](https://docs.microsoft.com/en-us/typography/opentype/spec/gdef#mark-glyph-sets-table)

**Enums**

- [`CaretValue`](#caretvalue) - [Caret Value Tables](https://docs.microsoft.com/en-us/typography/opentype/spec/gdef#caret-value-tables)
- [`GlyphClassDef`](#glyphclassdef) - Used in the [Glyph Class Definition Table](https://docs.microsoft.com/en-us/typography/opentype/spec/gdef#glyph-class-definition-table)

---

## read_fonts::tables::gdef::AttachList

*Struct*

[Attachment Point List Table](https://docs.microsoft.com/en-us/typography/opentype/spec/gdef#attachment-point-list-table)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn coverage_offset(self: &Self) -> Offset16` - Offset to Coverage table - from beginning of AttachList table
- `fn coverage(self: &Self) -> Result<CoverageTable<'a>, ReadError>` - Attempt to resolve [`coverage_offset`][Self::coverage_offset].
- `fn glyph_count(self: &Self) -> u16` - Number of glyphs with attachment points
- `fn attach_point_offsets(self: &Self) -> &'a [BigEndian<Offset16>]` - Array of offsets to AttachPoint tables-from beginning of
- `fn attach_points(self: &Self) -> ArrayOfOffsets<'a, AttachPoint<'a>, Offset16>` - A dynamically resolving wrapper for [`attach_point_offsets`][Self::attach_point_offsets].
- `fn coverage_offset_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_count_byte_range(self: &Self) -> Range<usize>`
- `fn attach_point_offsets_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::gdef::AttachPoint

*Struct*

Part of [AttachList]

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn point_count(self: &Self) -> u16` - Number of attachment points on this glyph
- `fn point_indices(self: &Self) -> &'a [BigEndian<u16>]` - Array of contour point indices -in increasing numerical order
- `fn point_count_byte_range(self: &Self) -> Range<usize>`
- `fn point_indices_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::gdef::CaretValue

*Enum*

[Caret Value Tables](https://docs.microsoft.com/en-us/typography/opentype/spec/gdef#caret-value-tables)

**Generic Parameters:**
- 'a

**Variants:**
- `Format1(CaretValueFormat1<'a>)`
- `Format2(CaretValueFormat2<'a>)`
- `Format3(CaretValueFormat3<'a>)`

**Methods:**

- `fn offset_data(self: &Self) -> FontData<'a>` - Return the `FontData` used to resolve offsets for this table.
- `fn caret_value_format(self: &Self) -> u16` - Format identifier: format = 1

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



## read_fonts::tables::gdef::CaretValueFormat1

*Struct*

[CaretValue Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/gdef#caretvalue-format-1)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn caret_value_format(self: &Self) -> u16` - Format identifier: format = 1
- `fn coordinate(self: &Self) -> i16` - X or Y value, in design units
- `fn caret_value_format_byte_range(self: &Self) -> Range<usize>`
- `fn coordinate_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::gdef::CaretValueFormat2

*Struct*

[CaretValue Format 2](https://docs.microsoft.com/en-us/typography/opentype/spec/gdef#caretvalue-format-2)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn caret_value_format(self: &Self) -> u16` - Format identifier: format = 2
- `fn caret_value_point_index(self: &Self) -> u16` - Contour point index on glyph
- `fn caret_value_format_byte_range(self: &Self) -> Range<usize>`
- `fn caret_value_point_index_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::gdef::CaretValueFormat3

*Struct*

[CaretValue Format 3](https://docs.microsoft.com/en-us/typography/opentype/spec/gdef#caretvalue-format-3)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn caret_value_format(self: &Self) -> u16` - Format identifier-format = 3
- `fn coordinate(self: &Self) -> i16` - X or Y value, in design units
- `fn device_offset(self: &Self) -> Offset16` - Offset to Device table (non-variable font) / Variation Index
- `fn device(self: &Self) -> Result<DeviceOrVariationIndex<'a>, ReadError>` - Attempt to resolve [`device_offset`][Self::device_offset].
- `fn caret_value_format_byte_range(self: &Self) -> Range<usize>`
- `fn coordinate_byte_range(self: &Self) -> Range<usize>`
- `fn device_offset_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::gdef::Gdef

*Struct*

[GDEF](https://docs.microsoft.com/en-us/typography/opentype/spec/gdef#gdef-header) 1.0

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> MajorMinor` - The major/minor version of the GDEF table
- `fn glyph_class_def_offset(self: &Self) -> Nullable<Offset16>` - Offset to class definition table for glyph type, from beginning
- `fn glyph_class_def(self: &Self) -> Option<Result<ClassDef<'a>, ReadError>>` - Attempt to resolve [`glyph_class_def_offset`][Self::glyph_class_def_offset].
- `fn attach_list_offset(self: &Self) -> Nullable<Offset16>` - Offset to attachment point list table, from beginning of GDEF
- `fn attach_list(self: &Self) -> Option<Result<AttachList<'a>, ReadError>>` - Attempt to resolve [`attach_list_offset`][Self::attach_list_offset].
- `fn lig_caret_list_offset(self: &Self) -> Nullable<Offset16>` - Offset to ligature caret list table, from beginning of GDEF
- `fn lig_caret_list(self: &Self) -> Option<Result<LigCaretList<'a>, ReadError>>` - Attempt to resolve [`lig_caret_list_offset`][Self::lig_caret_list_offset].
- `fn mark_attach_class_def_offset(self: &Self) -> Nullable<Offset16>` - Offset to class definition table for mark attachment type, from
- `fn mark_attach_class_def(self: &Self) -> Option<Result<ClassDef<'a>, ReadError>>` - Attempt to resolve [`mark_attach_class_def_offset`][Self::mark_attach_class_def_offset].
- `fn mark_glyph_sets_def_offset(self: &Self) -> Option<Nullable<Offset16>>` - Offset to the table of mark glyph set definitions, from
- `fn mark_glyph_sets_def(self: &Self) -> Option<Result<MarkGlyphSets<'a>, ReadError>>` - Attempt to resolve [`mark_glyph_sets_def_offset`][Self::mark_glyph_sets_def_offset].
- `fn item_var_store_offset(self: &Self) -> Option<Nullable<Offset32>>` - Offset to the Item Variation Store table, from beginning of
- `fn item_var_store(self: &Self) -> Option<Result<ItemVariationStore<'a>, ReadError>>` - Attempt to resolve [`item_var_store_offset`][Self::item_var_store_offset].
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_class_def_offset_byte_range(self: &Self) -> Range<usize>`
- `fn attach_list_offset_byte_range(self: &Self) -> Range<usize>`
- `fn lig_caret_list_offset_byte_range(self: &Self) -> Range<usize>`
- `fn mark_attach_class_def_offset_byte_range(self: &Self) -> Range<usize>`
- `fn mark_glyph_sets_def_offset_byte_range(self: &Self) -> Range<usize>`
- `fn item_var_store_offset_byte_range(self: &Self) -> Range<usize>`

**Traits:** TopLevelTable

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



## read_fonts::tables::gdef::GlyphClassDef

*Enum*

Used in the [Glyph Class Definition Table](https://docs.microsoft.com/en-us/typography/opentype/spec/gdef#glyph-class-definition-table)

**Variants:**
- `Base`
- `Ligature`
- `Mark`
- `Component`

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



## read_fonts::tables::gdef::LigCaretList

*Struct*

[Ligature Caret List Table](https://docs.microsoft.com/en-us/typography/opentype/spec/gdef#ligature-caret-list-table)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn coverage_offset(self: &Self) -> Offset16` - Offset to Coverage table - from beginning of LigCaretList table
- `fn coverage(self: &Self) -> Result<CoverageTable<'a>, ReadError>` - Attempt to resolve [`coverage_offset`][Self::coverage_offset].
- `fn lig_glyph_count(self: &Self) -> u16` - Number of ligature glyphs
- `fn lig_glyph_offsets(self: &Self) -> &'a [BigEndian<Offset16>]` - Array of offsets to LigGlyph tables, from beginning of
- `fn lig_glyphs(self: &Self) -> ArrayOfOffsets<'a, LigGlyph<'a>, Offset16>` - A dynamically resolving wrapper for [`lig_glyph_offsets`][Self::lig_glyph_offsets].
- `fn coverage_offset_byte_range(self: &Self) -> Range<usize>`
- `fn lig_glyph_count_byte_range(self: &Self) -> Range<usize>`
- `fn lig_glyph_offsets_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::gdef::LigGlyph

*Struct*

[Ligature Glyph Table](https://docs.microsoft.com/en-us/typography/opentype/spec/gdef#ligature-glyph-table)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn caret_count(self: &Self) -> u16` - Number of CaretValue tables for this ligature (components - 1)
- `fn caret_value_offsets(self: &Self) -> &'a [BigEndian<Offset16>]` - Array of offsets to CaretValue tables, from beginning of
- `fn caret_values(self: &Self) -> ArrayOfOffsets<'a, CaretValue<'a>, Offset16>` - A dynamically resolving wrapper for [`caret_value_offsets`][Self::caret_value_offsets].
- `fn caret_count_byte_range(self: &Self) -> Range<usize>`
- `fn caret_value_offsets_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::gdef::MarkGlyphSets

*Struct*

[Mark Glyph Sets Table](https://docs.microsoft.com/en-us/typography/opentype/spec/gdef#mark-glyph-sets-table)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format identifier == 1
- `fn mark_glyph_set_count(self: &Self) -> u16` - Number of mark glyph sets defined
- `fn coverage_offsets(self: &Self) -> &'a [BigEndian<Offset32>]` - Array of offsets to mark glyph set coverage tables, from the
- `fn coverages(self: &Self) -> ArrayOfOffsets<'a, CoverageTable<'a>, Offset32>` - A dynamically resolving wrapper for [`coverage_offsets`][Self::coverage_offsets].
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn mark_glyph_set_count_byte_range(self: &Self) -> Range<usize>`
- `fn coverage_offsets_byte_range(self: &Self) -> Range<usize>`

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



