**read_fonts > tables > gpos**

# Module: tables::gpos

## Contents

**Structs**

- [`AnchorFormat1`](#anchorformat1) - [Anchor Table Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#anchor-table-format-1-design-units): Design Units
- [`AnchorFormat2`](#anchorformat2) - [Anchor Table Format 2](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#anchor-table-format-2-design-units-plus-contour-point): Design Units Plus Contour Point
- [`AnchorFormat3`](#anchorformat3) - [Anchor Table Format 3](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#anchor-table-format-3-design-units-plus-device-or-variationindex-tables): Design Units Plus Device or VariationIndex Tables
- [`BaseArray`](#basearray) - Part of [MarkBasePosFormat1]
- [`BaseRecord`](#baserecord) - Part of [BaseArray]
- [`Class1Record`](#class1record) - Part of [PairPosFormat2]
- [`Class2Record`](#class2record) - Part of [PairPosFormat2]
- [`ComponentRecord`](#componentrecord) - Part of [MarkLigPosFormat1]
- [`CursivePosFormat1`](#cursiveposformat1) - [Cursive Attachment Positioning Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#cursive-attachment-positioning-format1-cursive-attachment): Cursvie attachment
- [`EntryExitRecord`](#entryexitrecord) - Part of [CursivePosFormat1]
- [`ExtensionPosFormat1`](#extensionposformat1) - [Extension Positioning Subtable Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#extension-positioning-subtable-format-1)
- [`Gpos`](#gpos) - [Class Definition Table Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#class-definition-table-format-1)
- [`LigatureArray`](#ligaturearray) - Part of [MarkLigPosFormat1]
- [`LigatureAttach`](#ligatureattach) - Part of [MarkLigPosFormat1]
- [`Mark2Array`](#mark2array) - Part of [MarkMarkPosFormat1]Class2Record
- [`Mark2Record`](#mark2record) - Part of [MarkMarkPosFormat1]
- [`MarkArray`](#markarray) - [Mark Array Table](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#mark-array-table)
- [`MarkBasePosFormat1`](#markbaseposformat1) - [Mark-to-Base Attachment Positioning Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#mark-to-base-attachment-positioning-format-1-mark-to-base-attachment-point): Mark-to-base Attachment Point
- [`MarkLigPosFormat1`](#markligposformat1) - [Mark-to-Ligature Positioning Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#mark-to-ligature-attachment-positioning-format-1-mark-to-ligature-attachment): Mark-to-Ligature Attachment
- [`MarkMarkPosFormat1`](#markmarkposformat1) - [Mark-to-Mark Attachment Positioning Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#mark-to-mark-attachment-positioning-format-1-mark-to-mark-attachment): Mark-to-Mark Attachment
- [`MarkRecord`](#markrecord) - Part of [MarkArray]
- [`PairPosFormat1`](#pairposformat1) - [Pair Adjustment Positioning Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#pair-adjustment-positioning-format-1-adjustments-for-glyph-pairs): Adjustments for Glyph Pairs
- [`PairPosFormat2`](#pairposformat2) - [Pair Adjustment Positioning Format 2](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#pair-adjustment-positioning-format-2-class-pair-adjustment): Class Pair Adjustment
- [`PairSet`](#pairset) - Part of [PairPosFormat1]
- [`PairValueRecord`](#pairvaluerecord) - Part of [PairSet]
- [`SinglePosFormat1`](#singleposformat1) - [Single Adjustment Positioning Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#single-adjustment-positioning-format-1-single-positioning-value): Single Positioning Value
- [`SinglePosFormat2`](#singleposformat2) - [Single Adjustment Positioning Format 2](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#single-adjustment-positioning-format-2-array-of-positioning-values): Array of Positioning Values
- [`ValueFormat`](#valueformat) - See [ValueRecord]

**Enums**

- [`AnchorTable`](#anchortable) - [Anchor Tables](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#anchor-tables)
- [`ExtensionSubtable`](#extensionsubtable) - A [GPOS Extension Positioning](https://learn.microsoft.com/en-us/typography/opentype/spec/gpos#lookuptype-9-extension-positioning) subtable
- [`PairPos`](#pairpos) - [Lookup Type 1](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#lookup-type-1-single-adjustment-positioning-subtable): Single Adjustment Positioning Subtable
- [`PositionLookup`](#positionlookup) - A [GPOS Lookup](https://learn.microsoft.com/en-us/typography/opentype/spec/gpos#gsubLookupTypeEnum) subtable.
- [`PositionSubtables`](#positionsubtables) - The subtables from a GPOS lookup.
- [`SinglePos`](#singlepos) - [Lookup Type 1](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#lookup-type-1-single-adjustment-positioning-subtable): Single Adjustment Positioning Subtable

**Type Aliases**

- [`PositionChainContext`](#positionchaincontext) - A GPOS [ChainedSequenceContext](super::layout::ChainedSequenceContext)
- [`PositionLookupList`](#positionlookuplist) - A typed GPOS [LookupList](super::layout::LookupList) table
- [`PositionSequenceContext`](#positionsequencecontext) - A GPOS [SequenceContext](super::layout::SequenceContext)

---

## read_fonts::tables::gpos::AnchorFormat1

*Struct*

[Anchor Table Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#anchor-table-format-1-design-units): Design Units

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn anchor_format(self: &Self) -> u16` - Format identifier, = 1
- `fn x_coordinate(self: &Self) -> i16` - Horizontal value, in design units
- `fn y_coordinate(self: &Self) -> i16` - Vertical value, in design units
- `fn anchor_format_byte_range(self: &Self) -> Range<usize>`
- `fn x_coordinate_byte_range(self: &Self) -> Range<usize>`
- `fn y_coordinate_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::gpos::AnchorFormat2

*Struct*

[Anchor Table Format 2](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#anchor-table-format-2-design-units-plus-contour-point): Design Units Plus Contour Point

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn anchor_format(self: &Self) -> u16` - Format identifier, = 2
- `fn x_coordinate(self: &Self) -> i16` - Horizontal value, in design units
- `fn y_coordinate(self: &Self) -> i16` - Vertical value, in design units
- `fn anchor_point(self: &Self) -> u16` - Index to glyph contour point
- `fn anchor_format_byte_range(self: &Self) -> Range<usize>`
- `fn x_coordinate_byte_range(self: &Self) -> Range<usize>`
- `fn y_coordinate_byte_range(self: &Self) -> Range<usize>`
- `fn anchor_point_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::gpos::AnchorFormat3

*Struct*

[Anchor Table Format 3](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#anchor-table-format-3-design-units-plus-device-or-variationindex-tables): Design Units Plus Device or VariationIndex Tables

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn anchor_format(self: &Self) -> u16` - Format identifier, = 3
- `fn x_coordinate(self: &Self) -> i16` - Horizontal value, in design units
- `fn y_coordinate(self: &Self) -> i16` - Vertical value, in design units
- `fn x_device_offset(self: &Self) -> Nullable<Offset16>` - Offset to Device table (non-variable font) / VariationIndex
- `fn x_device(self: &Self) -> Option<Result<DeviceOrVariationIndex<'a>, ReadError>>` - Attempt to resolve [`x_device_offset`][Self::x_device_offset].
- `fn y_device_offset(self: &Self) -> Nullable<Offset16>` - Offset to Device table (non-variable font) / VariationIndex
- `fn y_device(self: &Self) -> Option<Result<DeviceOrVariationIndex<'a>, ReadError>>` - Attempt to resolve [`y_device_offset`][Self::y_device_offset].
- `fn anchor_format_byte_range(self: &Self) -> Range<usize>`
- `fn x_coordinate_byte_range(self: &Self) -> Range<usize>`
- `fn y_coordinate_byte_range(self: &Self) -> Range<usize>`
- `fn x_device_offset_byte_range(self: &Self) -> Range<usize>`
- `fn y_device_offset_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::gpos::AnchorTable

*Enum*

[Anchor Tables](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#anchor-tables)
position one glyph with respect to another.

**Generic Parameters:**
- 'a

**Variants:**
- `Format1(AnchorFormat1<'a>)`
- `Format2(AnchorFormat2<'a>)`
- `Format3(AnchorFormat3<'a>)`

**Methods:**

- `fn offset_data(self: &Self) -> FontData<'a>` - Return the `FontData` used to resolve offsets for this table.
- `fn anchor_format(self: &Self) -> u16` - Format identifier, = 1
- `fn x_coordinate(self: &Self) -> i16` - Horizontal value, in design units
- `fn y_coordinate(self: &Self) -> i16` - Vertical value, in design units
- `fn x_device(self: &Self) -> Option<Result<DeviceOrVariationIndex<'a>, ReadError>>` - Attempt to resolve the `Device` or `VariationIndex` table for the
- `fn y_device(self: &Self) -> Option<Result<DeviceOrVariationIndex<'a>, ReadError>>` - Attempt to resolve the `Device` or `VariationIndex` table for the

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::gpos::BaseArray

*Struct*

Part of [MarkBasePosFormat1]

**Generic Parameters:**
- 'a

**Methods:**

- `fn read(data: FontData<'a>, mark_class_count: u16) -> Result<Self, ReadError>` - A constructor that requires additional arguments.
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn base_count(self: &Self) -> u16` - Number of BaseRecords
- `fn base_records(self: &Self) -> ComputedArray<'a, BaseRecord<'a>>` - Array of BaseRecords, in order of baseCoverage Index.
- `fn base_count_byte_range(self: &Self) -> Range<usize>`
- `fn base_records_byte_range(self: &Self) -> Range<usize>`

**Traits:** ReadArgs

**Trait Implementations:**

- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &u16) -> Result<Self, ReadError>`
- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::gpos::BaseRecord

*Struct*

Part of [BaseArray]

**Generic Parameters:**
- 'a

**Fields:**
- `base_anchor_offsets: &'a [BigEndian<Nullable<Offset16>>]` - Array of offsets (one per mark class) to Anchor tables. Offsets

**Methods:**

- `fn read(data: FontData<'a>, mark_class_count: u16) -> Result<Self, ReadError>` - A constructor that requires additional arguments.
- `fn base_anchor_offsets(self: &Self) -> &'a [BigEndian<Nullable<Offset16>>]` - Array of offsets (one per mark class) to Anchor tables. Offsets
- `fn base_anchors(self: &Self, data: FontData<'a>) -> ArrayOfNullableOffsets<'a, AnchorTable<'a>, Offset16>` - Array of offsets (one per mark class) to Anchor tables. Offsets

**Traits:** ReadArgs

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ComputeSize**
  - `fn compute_size(args: &u16) -> Result<usize, ReadError>`
- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &u16) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::gpos::Class1Record

*Struct*

Part of [PairPosFormat2]

**Generic Parameters:**
- 'a

**Fields:**
- `class2_records: crate::array::ComputedArray<'a, Class2Record>` - Array of Class2 records, ordered by classes in classDef2.

**Methods:**

- `fn class2_records(self: &Self) -> &ComputedArray<'a, Class2Record>` - Array of Class2 records, ordered by classes in classDef2.
- `fn read(data: FontData<'a>, class2_count: u16, value_format1: ValueFormat, value_format2: ValueFormat) -> Result<Self, ReadError>` - A constructor that requires additional arguments.

**Traits:** ReadArgs

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &(u16, ValueFormat, ValueFormat)) -> Result<Self, ReadError>`
- **ComputeSize**
  - `fn compute_size(args: &(u16, ValueFormat, ValueFormat)) -> Result<usize, ReadError>`



## read_fonts::tables::gpos::Class2Record

*Struct*

Part of [PairPosFormat2]

**Fields:**
- `value_record1: ValueRecord` - Positioning for first glyph — empty if valueFormat1 = 0.
- `value_record2: ValueRecord` - Positioning for second glyph — empty if valueFormat2 = 0.

**Methods:**

- `fn read(data: FontData<'a>, value_format1: ValueFormat, value_format2: ValueFormat) -> Result<Self, ReadError>` - A constructor that requires additional arguments.
- `fn value_record1(self: &Self) -> &ValueRecord` - Positioning for first glyph — empty if valueFormat1 = 0.
- `fn value_record2(self: &Self) -> &ValueRecord` - Positioning for second glyph — empty if valueFormat2 = 0.

**Traits:** ReadArgs

**Trait Implementations:**

- **ComputeSize**
  - `fn compute_size(args: &(ValueFormat, ValueFormat)) -> Result<usize, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &(ValueFormat, ValueFormat)) -> Result<Self, ReadError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::tables::gpos::ComponentRecord

*Struct*

Part of [MarkLigPosFormat1]

**Generic Parameters:**
- 'a

**Fields:**
- `ligature_anchor_offsets: &'a [BigEndian<Nullable<Offset16>>]` - Array of offsets (one per class) to Anchor tables. Offsets are

**Methods:**

- `fn read(data: FontData<'a>, mark_class_count: u16) -> Result<Self, ReadError>` - A constructor that requires additional arguments.
- `fn ligature_anchor_offsets(self: &Self) -> &'a [BigEndian<Nullable<Offset16>>]` - Array of offsets (one per class) to Anchor tables. Offsets are
- `fn ligature_anchors(self: &Self, data: FontData<'a>) -> ArrayOfNullableOffsets<'a, AnchorTable<'a>, Offset16>` - Array of offsets (one per class) to Anchor tables. Offsets are

**Traits:** ReadArgs

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &u16) -> Result<Self, ReadError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ComputeSize**
  - `fn compute_size(args: &u16) -> Result<usize, ReadError>`



## read_fonts::tables::gpos::CursivePosFormat1

*Struct*

[Cursive Attachment Positioning Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#cursive-attachment-positioning-format1-cursive-attachment): Cursvie attachment

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn pos_format(self: &Self) -> u16` - Format identifier: format = 1
- `fn coverage_offset(self: &Self) -> Offset16` - Offset to Coverage table, from beginning of CursivePos subtable.
- `fn coverage(self: &Self) -> Result<CoverageTable<'a>, ReadError>` - Attempt to resolve [`coverage_offset`][Self::coverage_offset].
- `fn entry_exit_count(self: &Self) -> u16` - Number of EntryExit records
- `fn entry_exit_record(self: &Self) -> &'a [EntryExitRecord]` - Array of EntryExit records, in Coverage index order.
- `fn pos_format_byte_range(self: &Self) -> Range<usize>`
- `fn coverage_offset_byte_range(self: &Self) -> Range<usize>`
- `fn entry_exit_count_byte_range(self: &Self) -> Range<usize>`
- `fn entry_exit_record_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::gpos::EntryExitRecord

*Struct*

Part of [CursivePosFormat1]

**Fields:**
- `entry_anchor_offset: BigEndian<Nullable<Offset16>>` - Offset to entryAnchor table, from beginning of CursivePos
- `exit_anchor_offset: BigEndian<Nullable<Offset16>>` - Offset to exitAnchor table, from beginning of CursivePos

**Methods:**

- `fn entry_anchor_offset(self: &Self) -> Nullable<Offset16>` - Offset to entryAnchor table, from beginning of CursivePos
- `fn entry_anchor<'a>(self: &Self, data: FontData<'a>) -> Option<Result<AnchorTable<'a>, ReadError>>` - Offset to entryAnchor table, from beginning of CursivePos
- `fn exit_anchor_offset(self: &Self) -> Nullable<Offset16>` - Offset to exitAnchor table, from beginning of CursivePos
- `fn exit_anchor<'a>(self: &Self, data: FontData<'a>) -> Option<Result<AnchorTable<'a>, ReadError>>` - Offset to exitAnchor table, from beginning of CursivePos

**Traits:** Zeroable, AnyBitPattern, FixedSize, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::gpos::ExtensionPosFormat1

*Struct*

[Extension Positioning Subtable Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#extension-positioning-subtable-format-1)

**Generic Parameters:**
- 'a
- T

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn pos_format(self: &Self) -> u16` - Format identifier: format = 1
- `fn extension_lookup_type(self: &Self) -> u16` - Lookup type of subtable referenced by extensionOffset (i.e. the
- `fn extension_offset(self: &Self) -> Offset32` - Offset to the extension subtable, of lookup type
- `fn extension(self: &Self) -> Result<T, ReadError>` - Attempt to resolve [`extension_offset`][Self::extension_offset].
- `fn pos_format_byte_range(self: &Self) -> Range<usize>`
- `fn extension_lookup_type_byte_range(self: &Self) -> Range<usize>`
- `fn extension_offset_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`
- **ExtensionLookup**
  - `fn extension(self: &Self) -> Result<T, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::gpos::ExtensionSubtable

*Enum*

A [GPOS Extension Positioning](https://learn.microsoft.com/en-us/typography/opentype/spec/gpos#lookuptype-9-extension-positioning) subtable

**Generic Parameters:**
- 'a

**Variants:**
- `Single(ExtensionPosFormat1<'a, SinglePos<'a>>)`
- `Pair(ExtensionPosFormat1<'a, PairPos<'a>>)`
- `Cursive(ExtensionPosFormat1<'a, CursivePosFormat1<'a>>)`
- `MarkToBase(ExtensionPosFormat1<'a, MarkBasePosFormat1<'a>>)`
- `MarkToLig(ExtensionPosFormat1<'a, MarkLigPosFormat1<'a>>)`
- `MarkToMark(ExtensionPosFormat1<'a, MarkMarkPosFormat1<'a>>)`
- `Contextual(ExtensionPosFormat1<'a, PositionSequenceContext<'a>>)`
- `ChainContextual(ExtensionPosFormat1<'a, PositionChainContext<'a>>)`

**Trait Implementations:**

- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`
- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(bytes: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::gpos::Gpos

*Struct*

[Class Definition Table Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#class-definition-table-format-1)
[GPOS Version 1.0](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#gpos-header)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> MajorMinor` - The major and minor version of the GPOS table, as a tuple (u16, u16)
- `fn script_list_offset(self: &Self) -> Offset16` - Offset to ScriptList table, from beginning of GPOS table
- `fn script_list(self: &Self) -> Result<ScriptList<'a>, ReadError>` - Attempt to resolve [`script_list_offset`][Self::script_list_offset].
- `fn feature_list_offset(self: &Self) -> Offset16` - Offset to FeatureList table, from beginning of GPOS table
- `fn feature_list(self: &Self) -> Result<FeatureList<'a>, ReadError>` - Attempt to resolve [`feature_list_offset`][Self::feature_list_offset].
- `fn lookup_list_offset(self: &Self) -> Offset16` - Offset to LookupList table, from beginning of GPOS table
- `fn lookup_list(self: &Self) -> Result<PositionLookupList<'a>, ReadError>` - Attempt to resolve [`lookup_list_offset`][Self::lookup_list_offset].
- `fn feature_variations_offset(self: &Self) -> Option<Nullable<Offset32>>`
- `fn feature_variations(self: &Self) -> Option<Result<FeatureVariations<'a>, ReadError>>` - Attempt to resolve [`feature_variations_offset`][Self::feature_variations_offset].
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn script_list_offset_byte_range(self: &Self) -> Range<usize>`
- `fn feature_list_offset_byte_range(self: &Self) -> Range<usize>`
- `fn lookup_list_offset_byte_range(self: &Self) -> Range<usize>`
- `fn feature_variations_offset_byte_range(self: &Self) -> Range<usize>`
- `fn collect_features(self: &Self, scripts: &IntSet<Tag>, languages: &IntSet<Tag>, features: &IntSet<Tag>) -> Result<IntSet<u16>, ReadError>` - Return a set of all feature indices underneath the specified scripts, languages and features
- `fn collect_lookups(self: &Self, feature_indices: &IntSet<u16>) -> Result<IntSet<u16>, ReadError>` - Return a set of lookups referenced by the specified features
- `fn closure_lookups(self: &Self, glyphs: &IntSet<GlyphId>, lookup_indices: & mut IntSet<u16>) -> Result<(), ReadError>` - Update the set of lookup indices with all lookups reachable from specified glyph set and lookup_indices.

**Traits:** TopLevelTable

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::gpos::LigatureArray

*Struct*

Part of [MarkLigPosFormat1]

**Generic Parameters:**
- 'a

**Methods:**

- `fn read(data: FontData<'a>, mark_class_count: u16) -> Result<Self, ReadError>` - A constructor that requires additional arguments.
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn ligature_count(self: &Self) -> u16` - Number of LigatureAttach table offsets
- `fn ligature_attach_offsets(self: &Self) -> &'a [BigEndian<Offset16>]` - Array of offsets to LigatureAttach tables. Offsets are from
- `fn ligature_attaches(self: &Self) -> ArrayOfOffsets<'a, LigatureAttach<'a>, Offset16>` - A dynamically resolving wrapper for [`ligature_attach_offsets`][Self::ligature_attach_offsets].
- `fn ligature_count_byte_range(self: &Self) -> Range<usize>`
- `fn ligature_attach_offsets_byte_range(self: &Self) -> Range<usize>`

**Traits:** ReadArgs

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &u16) -> Result<Self, ReadError>`



## read_fonts::tables::gpos::LigatureAttach

*Struct*

Part of [MarkLigPosFormat1]

**Generic Parameters:**
- 'a

**Methods:**

- `fn read(data: FontData<'a>, mark_class_count: u16) -> Result<Self, ReadError>` - A constructor that requires additional arguments.
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn component_count(self: &Self) -> u16` - Number of ComponentRecords in this ligature
- `fn component_records(self: &Self) -> ComputedArray<'a, ComponentRecord<'a>>` - Array of Component records, ordered in writing direction.
- `fn component_count_byte_range(self: &Self) -> Range<usize>`
- `fn component_records_byte_range(self: &Self) -> Range<usize>`

**Traits:** ReadArgs

**Trait Implementations:**

- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &u16) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::gpos::Mark2Array

*Struct*

Part of [MarkMarkPosFormat1]Class2Record

**Generic Parameters:**
- 'a

**Methods:**

- `fn read(data: FontData<'a>, mark_class_count: u16) -> Result<Self, ReadError>` - A constructor that requires additional arguments.
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn mark2_count(self: &Self) -> u16` - Number of Mark2 records
- `fn mark2_records(self: &Self) -> ComputedArray<'a, Mark2Record<'a>>` - Array of Mark2Records, in Coverage order.
- `fn mark2_count_byte_range(self: &Self) -> Range<usize>`
- `fn mark2_records_byte_range(self: &Self) -> Range<usize>`

**Traits:** ReadArgs

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &u16) -> Result<Self, ReadError>`



## read_fonts::tables::gpos::Mark2Record

*Struct*

Part of [MarkMarkPosFormat1]

**Generic Parameters:**
- 'a

**Fields:**
- `mark2_anchor_offsets: &'a [BigEndian<Nullable<Offset16>>]` - Array of offsets (one per class) to Anchor tables. Offsets are

**Methods:**

- `fn mark2_anchor_offsets(self: &Self) -> &'a [BigEndian<Nullable<Offset16>>]` - Array of offsets (one per class) to Anchor tables. Offsets are
- `fn mark2_anchors(self: &Self, data: FontData<'a>) -> ArrayOfNullableOffsets<'a, AnchorTable<'a>, Offset16>` - Array of offsets (one per class) to Anchor tables. Offsets are
- `fn read(data: FontData<'a>, mark_class_count: u16) -> Result<Self, ReadError>` - A constructor that requires additional arguments.

**Traits:** ReadArgs

**Trait Implementations:**

- **ComputeSize**
  - `fn compute_size(args: &u16) -> Result<usize, ReadError>`
- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &u16) -> Result<Self, ReadError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::gpos::MarkArray

*Struct*

[Mark Array Table](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#mark-array-table)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn mark_count(self: &Self) -> u16` - Number of MarkRecords
- `fn mark_records(self: &Self) -> &'a [MarkRecord]` - Array of MarkRecords, ordered by corresponding glyphs in the
- `fn mark_count_byte_range(self: &Self) -> Range<usize>`
- `fn mark_records_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::gpos::MarkBasePosFormat1

*Struct*

[Mark-to-Base Attachment Positioning Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#mark-to-base-attachment-positioning-format-1-mark-to-base-attachment-point): Mark-to-base Attachment Point

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn pos_format(self: &Self) -> u16` - Format identifier: format = 1
- `fn mark_coverage_offset(self: &Self) -> Offset16` - Offset to markCoverage table, from beginning of MarkBasePos
- `fn mark_coverage(self: &Self) -> Result<CoverageTable<'a>, ReadError>` - Attempt to resolve [`mark_coverage_offset`][Self::mark_coverage_offset].
- `fn base_coverage_offset(self: &Self) -> Offset16` - Offset to baseCoverage table, from beginning of MarkBasePos
- `fn base_coverage(self: &Self) -> Result<CoverageTable<'a>, ReadError>` - Attempt to resolve [`base_coverage_offset`][Self::base_coverage_offset].
- `fn mark_class_count(self: &Self) -> u16` - Number of classes defined for marks
- `fn mark_array_offset(self: &Self) -> Offset16` - Offset to MarkArray table, from beginning of MarkBasePos
- `fn mark_array(self: &Self) -> Result<MarkArray<'a>, ReadError>` - Attempt to resolve [`mark_array_offset`][Self::mark_array_offset].
- `fn base_array_offset(self: &Self) -> Offset16` - Offset to BaseArray table, from beginning of MarkBasePos
- `fn base_array(self: &Self) -> Result<BaseArray<'a>, ReadError>` - Attempt to resolve [`base_array_offset`][Self::base_array_offset].
- `fn pos_format_byte_range(self: &Self) -> Range<usize>`
- `fn mark_coverage_offset_byte_range(self: &Self) -> Range<usize>`
- `fn base_coverage_offset_byte_range(self: &Self) -> Range<usize>`
- `fn mark_class_count_byte_range(self: &Self) -> Range<usize>`
- `fn mark_array_offset_byte_range(self: &Self) -> Range<usize>`
- `fn base_array_offset_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::gpos::MarkLigPosFormat1

*Struct*

[Mark-to-Ligature Positioning Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#mark-to-ligature-attachment-positioning-format-1-mark-to-ligature-attachment): Mark-to-Ligature Attachment

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn pos_format(self: &Self) -> u16` - Format identifier: format = 1
- `fn mark_coverage_offset(self: &Self) -> Offset16` - Offset to markCoverage table, from beginning of MarkLigPos
- `fn mark_coverage(self: &Self) -> Result<CoverageTable<'a>, ReadError>` - Attempt to resolve [`mark_coverage_offset`][Self::mark_coverage_offset].
- `fn ligature_coverage_offset(self: &Self) -> Offset16` - Offset to ligatureCoverage table, from beginning of MarkLigPos
- `fn ligature_coverage(self: &Self) -> Result<CoverageTable<'a>, ReadError>` - Attempt to resolve [`ligature_coverage_offset`][Self::ligature_coverage_offset].
- `fn mark_class_count(self: &Self) -> u16` - Number of defined mark classes
- `fn mark_array_offset(self: &Self) -> Offset16` - Offset to MarkArray table, from beginning of MarkLigPos
- `fn mark_array(self: &Self) -> Result<MarkArray<'a>, ReadError>` - Attempt to resolve [`mark_array_offset`][Self::mark_array_offset].
- `fn ligature_array_offset(self: &Self) -> Offset16` - Offset to LigatureArray table, from beginning of MarkLigPos
- `fn ligature_array(self: &Self) -> Result<LigatureArray<'a>, ReadError>` - Attempt to resolve [`ligature_array_offset`][Self::ligature_array_offset].
- `fn pos_format_byte_range(self: &Self) -> Range<usize>`
- `fn mark_coverage_offset_byte_range(self: &Self) -> Range<usize>`
- `fn ligature_coverage_offset_byte_range(self: &Self) -> Range<usize>`
- `fn mark_class_count_byte_range(self: &Self) -> Range<usize>`
- `fn mark_array_offset_byte_range(self: &Self) -> Range<usize>`
- `fn ligature_array_offset_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::gpos::MarkMarkPosFormat1

*Struct*

[Mark-to-Mark Attachment Positioning Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#mark-to-mark-attachment-positioning-format-1-mark-to-mark-attachment): Mark-to-Mark Attachment

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn pos_format(self: &Self) -> u16` - Format identifier: format = 1
- `fn mark1_coverage_offset(self: &Self) -> Offset16` - Offset to Combining Mark Coverage table, from beginning of
- `fn mark1_coverage(self: &Self) -> Result<CoverageTable<'a>, ReadError>` - Attempt to resolve [`mark1_coverage_offset`][Self::mark1_coverage_offset].
- `fn mark2_coverage_offset(self: &Self) -> Offset16` - Offset to Base Mark Coverage table, from beginning of
- `fn mark2_coverage(self: &Self) -> Result<CoverageTable<'a>, ReadError>` - Attempt to resolve [`mark2_coverage_offset`][Self::mark2_coverage_offset].
- `fn mark_class_count(self: &Self) -> u16` - Number of Combining Mark classes defined
- `fn mark1_array_offset(self: &Self) -> Offset16` - Offset to MarkArray table for mark1, from beginning of
- `fn mark1_array(self: &Self) -> Result<MarkArray<'a>, ReadError>` - Attempt to resolve [`mark1_array_offset`][Self::mark1_array_offset].
- `fn mark2_array_offset(self: &Self) -> Offset16` - Offset to Mark2Array table for mark2, from beginning of
- `fn mark2_array(self: &Self) -> Result<Mark2Array<'a>, ReadError>` - Attempt to resolve [`mark2_array_offset`][Self::mark2_array_offset].
- `fn pos_format_byte_range(self: &Self) -> Range<usize>`
- `fn mark1_coverage_offset_byte_range(self: &Self) -> Range<usize>`
- `fn mark2_coverage_offset_byte_range(self: &Self) -> Range<usize>`
- `fn mark_class_count_byte_range(self: &Self) -> Range<usize>`
- `fn mark1_array_offset_byte_range(self: &Self) -> Range<usize>`
- `fn mark2_array_offset_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::gpos::MarkRecord

*Struct*

Part of [MarkArray]

**Fields:**
- `mark_class: BigEndian<u16>` - Class defined for the associated mark.
- `mark_anchor_offset: BigEndian<Offset16>` - Offset to Anchor table, from beginning of MarkArray table.

**Methods:**

- `fn mark_class(self: &Self) -> u16` - Class defined for the associated mark.
- `fn mark_anchor_offset(self: &Self) -> Offset16` - Offset to Anchor table, from beginning of MarkArray table.
- `fn mark_anchor<'a>(self: &Self, data: FontData<'a>) -> Result<AnchorTable<'a>, ReadError>` - Offset to Anchor table, from beginning of MarkArray table.

**Traits:** Copy, Zeroable, AnyBitPattern, FixedSize

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::tables::gpos::PairPos

*Enum*

[Lookup Type 1](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#lookup-type-1-single-adjustment-positioning-subtable): Single Adjustment Positioning Subtable

**Generic Parameters:**
- 'a

**Variants:**
- `Format1(PairPosFormat1<'a>)`
- `Format2(PairPosFormat2<'a>)`

**Methods:**

- `fn offset_data(self: &Self) -> FontData<'a>` - Return the `FontData` used to resolve offsets for this table.
- `fn pos_format(self: &Self) -> u16` - Format identifier: format = 1
- `fn coverage_offset(self: &Self) -> Offset16` - Offset to Coverage table, from beginning of PairPos subtable.
- `fn value_format1(self: &Self) -> ValueFormat` - Defines the types of data in valueRecord1 — for the first
- `fn value_format2(self: &Self) -> ValueFormat` - Defines the types of data in valueRecord2 — for the second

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
- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`



## read_fonts::tables::gpos::PairPosFormat1

*Struct*

[Pair Adjustment Positioning Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#pair-adjustment-positioning-format-1-adjustments-for-glyph-pairs): Adjustments for Glyph Pairs

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn pos_format(self: &Self) -> u16` - Format identifier: format = 1
- `fn coverage_offset(self: &Self) -> Offset16` - Offset to Coverage table, from beginning of PairPos subtable.
- `fn coverage(self: &Self) -> Result<CoverageTable<'a>, ReadError>` - Attempt to resolve [`coverage_offset`][Self::coverage_offset].
- `fn value_format1(self: &Self) -> ValueFormat` - Defines the types of data in valueRecord1 — for the first
- `fn value_format2(self: &Self) -> ValueFormat` - Defines the types of data in valueRecord2 — for the second
- `fn pair_set_count(self: &Self) -> u16` - Number of PairSet tables
- `fn pair_set_offsets(self: &Self) -> &'a [BigEndian<Offset16>]` - Array of offsets to PairSet tables. Offsets are from beginning
- `fn pair_sets(self: &Self) -> ArrayOfOffsets<'a, PairSet<'a>, Offset16>` - A dynamically resolving wrapper for [`pair_set_offsets`][Self::pair_set_offsets].
- `fn pos_format_byte_range(self: &Self) -> Range<usize>`
- `fn coverage_offset_byte_range(self: &Self) -> Range<usize>`
- `fn value_format1_byte_range(self: &Self) -> Range<usize>`
- `fn value_format2_byte_range(self: &Self) -> Range<usize>`
- `fn pair_set_count_byte_range(self: &Self) -> Range<usize>`
- `fn pair_set_offsets_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::gpos::PairPosFormat2

*Struct*

[Pair Adjustment Positioning Format 2](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#pair-adjustment-positioning-format-2-class-pair-adjustment): Class Pair Adjustment

**Generic Parameters:**
- 'a

**Methods:**

- `fn values(self: &Self, class1: u16, class2: u16, context: &ValueContext) -> Result<[Value; 2], ReadError>` - Returns the pair of values for the given classes, optionally accounting
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn pos_format(self: &Self) -> u16` - Format identifier: format = 2
- `fn coverage_offset(self: &Self) -> Offset16` - Offset to Coverage table, from beginning of PairPos subtable.
- `fn coverage(self: &Self) -> Result<CoverageTable<'a>, ReadError>` - Attempt to resolve [`coverage_offset`][Self::coverage_offset].
- `fn value_format1(self: &Self) -> ValueFormat` - ValueRecord definition — for the first glyph of the pair (may
- `fn value_format2(self: &Self) -> ValueFormat` - ValueRecord definition — for the second glyph of the pair
- `fn class_def1_offset(self: &Self) -> Offset16` - Offset to ClassDef table, from beginning of PairPos subtable
- `fn class_def1(self: &Self) -> Result<ClassDef<'a>, ReadError>` - Attempt to resolve [`class_def1_offset`][Self::class_def1_offset].
- `fn class_def2_offset(self: &Self) -> Offset16` - Offset to ClassDef table, from beginning of PairPos subtable
- `fn class_def2(self: &Self) -> Result<ClassDef<'a>, ReadError>` - Attempt to resolve [`class_def2_offset`][Self::class_def2_offset].
- `fn class1_count(self: &Self) -> u16` - Number of classes in classDef1 table — includes Class 0.
- `fn class2_count(self: &Self) -> u16` - Number of classes in classDef2 table — includes Class 0.
- `fn class1_records(self: &Self) -> ComputedArray<'a, Class1Record<'a>>` - Array of Class1 records, ordered by classes in classDef1.
- `fn pos_format_byte_range(self: &Self) -> Range<usize>`
- `fn coverage_offset_byte_range(self: &Self) -> Range<usize>`
- `fn value_format1_byte_range(self: &Self) -> Range<usize>`
- `fn value_format2_byte_range(self: &Self) -> Range<usize>`
- `fn class_def1_offset_byte_range(self: &Self) -> Range<usize>`
- `fn class_def2_offset_byte_range(self: &Self) -> Range<usize>`
- `fn class1_count_byte_range(self: &Self) -> Range<usize>`
- `fn class2_count_byte_range(self: &Self) -> Range<usize>`
- `fn class1_records_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`



## read_fonts::tables::gpos::PairSet

*Struct*

Part of [PairPosFormat1]

**Generic Parameters:**
- 'a

**Methods:**

- `fn read(data: FontData<'a>, value_format1: ValueFormat, value_format2: ValueFormat) -> Result<Self, ReadError>` - A constructor that requires additional arguments.
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn pair_value_count(self: &Self) -> u16` - Number of PairValueRecords
- `fn pair_value_records(self: &Self) -> ComputedArray<'a, PairValueRecord>` - Array of PairValueRecords, ordered by glyph ID of the second
- `fn pair_value_count_byte_range(self: &Self) -> Range<usize>`
- `fn pair_value_records_byte_range(self: &Self) -> Range<usize>`

**Traits:** ReadArgs

**Trait Implementations:**

- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &(ValueFormat, ValueFormat)) -> Result<Self, ReadError>`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::gpos::PairValueRecord

*Struct*

Part of [PairSet]

**Fields:**
- `second_glyph: BigEndian<GlyphId16>` - Glyph ID of second glyph in the pair (first glyph is listed in
- `value_record1: ValueRecord` - Positioning data for the first glyph in the pair.
- `value_record2: ValueRecord` - Positioning data for the second glyph in the pair.

**Methods:**

- `fn second_glyph(self: &Self) -> GlyphId16` - Glyph ID of second glyph in the pair (first glyph is listed in
- `fn value_record1(self: &Self) -> &ValueRecord` - Positioning data for the first glyph in the pair.
- `fn value_record2(self: &Self) -> &ValueRecord` - Positioning data for the second glyph in the pair.
- `fn read(data: FontData<'a>, value_format1: ValueFormat, value_format2: ValueFormat) -> Result<Self, ReadError>` - A constructor that requires additional arguments.

**Traits:** ReadArgs

**Trait Implementations:**

- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &(ValueFormat, ValueFormat)) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ComputeSize**
  - `fn compute_size(args: &(ValueFormat, ValueFormat)) -> Result<usize, ReadError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::tables::gpos::PositionChainContext

*Type Alias*: `super::layout::ChainedSequenceContext<'a>`

A GPOS [ChainedSequenceContext](super::layout::ChainedSequenceContext)



## read_fonts::tables::gpos::PositionLookup

*Enum*

A [GPOS Lookup](https://learn.microsoft.com/en-us/typography/opentype/spec/gpos#gsubLookupTypeEnum) subtable.

**Generic Parameters:**
- 'a

**Variants:**
- `Single(Lookup<'a, SinglePos<'a>>)`
- `Pair(Lookup<'a, PairPos<'a>>)`
- `Cursive(Lookup<'a, CursivePosFormat1<'a>>)`
- `MarkToBase(Lookup<'a, MarkBasePosFormat1<'a>>)`
- `MarkToLig(Lookup<'a, MarkLigPosFormat1<'a>>)`
- `MarkToMark(Lookup<'a, MarkMarkPosFormat1<'a>>)`
- `Contextual(Lookup<'a, PositionSequenceContext<'a>>)`
- `ChainContextual(Lookup<'a, PositionChainContext<'a>>)`
- `Extension(Lookup<'a, ExtensionSubtable<'a>>)`

**Methods:**

- `fn lookup_flag(self: &Self) -> LookupFlag`
- `fn lookup_type(self: &Self) -> u16` - Different enumerations for GSUB and GPOS
- `fn mark_filtering_set(self: &Self) -> Option<u16>`
- `fn subtables(self: &Self) -> Result<PositionSubtables<'a>, ReadError>` - Return the subtables for this lookup.

**Trait Implementations:**

- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`
- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(bytes: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::gpos::PositionLookupList

*Type Alias*: `super::layout::LookupList<'a, PositionLookup<'a>>`

A typed GPOS [LookupList](super::layout::LookupList) table



## read_fonts::tables::gpos::PositionSequenceContext

*Type Alias*: `super::layout::SequenceContext<'a>`

A GPOS [SequenceContext](super::layout::SequenceContext)



## read_fonts::tables::gpos::PositionSubtables

*Enum*

The subtables from a GPOS lookup.

This type is a convenience that removes the need to dig into the
[`PositionLookup`] enum in order to access subtables, and it also abstracts
away the distinction between extension and non-extension lookups.

**Generic Parameters:**
- 'a

**Variants:**
- `Single(super::layout::Subtables<'a, SinglePos<'a>, ExtensionPosFormat1<'a, SinglePos<'a>>>)`
- `Pair(super::layout::Subtables<'a, PairPos<'a>, ExtensionPosFormat1<'a, PairPos<'a>>>)`
- `Cursive(super::layout::Subtables<'a, CursivePosFormat1<'a>, ExtensionPosFormat1<'a, CursivePosFormat1<'a>>>)`
- `MarkToBase(super::layout::Subtables<'a, MarkBasePosFormat1<'a>, ExtensionPosFormat1<'a, MarkBasePosFormat1<'a>>>)`
- `MarkToLig(super::layout::Subtables<'a, MarkLigPosFormat1<'a>, ExtensionPosFormat1<'a, MarkLigPosFormat1<'a>>>)`
- `MarkToMark(super::layout::Subtables<'a, MarkMarkPosFormat1<'a>, ExtensionPosFormat1<'a, MarkMarkPosFormat1<'a>>>)`
- `Contextual(super::layout::Subtables<'a, PositionSequenceContext<'a>, ExtensionPosFormat1<'a, PositionSequenceContext<'a>>>)`
- `ChainContextual(super::layout::Subtables<'a, PositionChainContext<'a>, ExtensionPosFormat1<'a, PositionChainContext<'a>>>)`
- `EmptyExtension` - An extension lookup did not have any subtables



## read_fonts::tables::gpos::SinglePos

*Enum*

[Lookup Type 1](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#lookup-type-1-single-adjustment-positioning-subtable): Single Adjustment Positioning Subtable

**Generic Parameters:**
- 'a

**Variants:**
- `Format1(SinglePosFormat1<'a>)`
- `Format2(SinglePosFormat2<'a>)`

**Methods:**

- `fn offset_data(self: &Self) -> FontData<'a>` - Return the `FontData` used to resolve offsets for this table.
- `fn pos_format(self: &Self) -> u16` - Format identifier: format = 1
- `fn coverage_offset(self: &Self) -> Offset16` - Offset to Coverage table, from beginning of SinglePos subtable.
- `fn value_format(self: &Self) -> ValueFormat` - Defines the types of data in the ValueRecord.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::gpos::SinglePosFormat1

*Struct*

[Single Adjustment Positioning Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#single-adjustment-positioning-format-1-single-positioning-value): Single Positioning Value

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn pos_format(self: &Self) -> u16` - Format identifier: format = 1
- `fn coverage_offset(self: &Self) -> Offset16` - Offset to Coverage table, from beginning of SinglePos subtable.
- `fn coverage(self: &Self) -> Result<CoverageTable<'a>, ReadError>` - Attempt to resolve [`coverage_offset`][Self::coverage_offset].
- `fn value_format(self: &Self) -> ValueFormat` - Defines the types of data in the ValueRecord.
- `fn value_record(self: &Self) -> ValueRecord` - Defines positioning value(s) — applied to all glyphs in the
- `fn pos_format_byte_range(self: &Self) -> Range<usize>`
- `fn coverage_offset_byte_range(self: &Self) -> Range<usize>`
- `fn value_format_byte_range(self: &Self) -> Range<usize>`
- `fn value_record_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::gpos::SinglePosFormat2

*Struct*

[Single Adjustment Positioning Format 2](https://docs.microsoft.com/en-us/typography/opentype/spec/gpos#single-adjustment-positioning-format-2-array-of-positioning-values): Array of Positioning Values

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn pos_format(self: &Self) -> u16` - Format identifier: format = 2
- `fn coverage_offset(self: &Self) -> Offset16` - Offset to Coverage table, from beginning of SinglePos subtable.
- `fn coverage(self: &Self) -> Result<CoverageTable<'a>, ReadError>` - Attempt to resolve [`coverage_offset`][Self::coverage_offset].
- `fn value_format(self: &Self) -> ValueFormat` - Defines the types of data in the ValueRecords.
- `fn value_count(self: &Self) -> u16` - Number of ValueRecords — must equal glyphCount in the
- `fn value_records(self: &Self) -> ComputedArray<'a, ValueRecord>` - Array of ValueRecords — positioning values applied to glyphs.
- `fn pos_format_byte_range(self: &Self) -> Range<usize>`
- `fn coverage_offset_byte_range(self: &Self) -> Range<usize>`
- `fn value_format_byte_range(self: &Self) -> Range<usize>`
- `fn value_count_byte_range(self: &Self) -> Range<usize>`
- `fn value_records_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::gpos::ValueFormat

*Struct*

See [ValueRecord]

**Methods:**

- `fn record_byte_len(self: Self) -> usize` - Return the number of bytes required to store a [`ValueRecord`] in this format.
- `fn empty() -> Self` - Returns an empty set of flags.
- `fn all() -> Self` - Returns the set containing all flags.
- `fn bits(self: &Self) -> u16` - Returns the raw value of the flags currently stored.
- `fn from_bits(bits: u16) -> Option<Self>` - Convert from underlying bit representation, unless that
- `fn from_bits_truncate(bits: u16) -> Self` - Convert from underlying bit representation, dropping any bits
- `fn is_empty(self: &Self) -> bool` - Returns `true` if no flags are currently stored.
- `fn intersects(self: &Self, other: Self) -> bool` - Returns `true` if there are flags common to both `self` and `other`.
- `fn contains(self: &Self, other: Self) -> bool` - Returns `true` if all of the flags in `other` are contained within `self`.
- `fn insert(self: & mut Self, other: Self)` - Inserts the specified flags in-place.
- `fn remove(self: & mut Self, other: Self)` - Removes the specified flags in-place.
- `fn toggle(self: & mut Self, other: Self)` - Toggles the specified flags in-place.
- `fn intersection(self: Self, other: Self) -> Self` - Returns the intersection between the flags in `self` and
- `fn union(self: Self, other: Self) -> Self` - Returns the union of between the flags in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - Returns the difference between the flags in `self` and `other`.

**Traits:** Zeroable, AnyBitPattern, Copy, Eq

**Trait Implementations:**

- **BitOr**
  - `fn bitor(self: Self, other: ValueFormat) -> Self` - Returns the union of the two sets of flags.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - Disables all flags disabled in the set.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - Returns the set difference of the two sets of flags.
- **Binary**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - Adds the set of flags.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - Returns the left flags, but with all the right flags toggled.
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - Disables all flags enabled in the set.
- **Not**
  - `fn not(self: Self) -> Self` - Returns the complement of this set of flags.
- **Octal**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - Toggles the set of flags.
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - Returns the intersection between the two sets of flags.
- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Scalar**
  - `fn to_raw(self: Self) -> <Self as >::Raw`
  - `fn from_raw(raw: <Self as >::Raw) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



