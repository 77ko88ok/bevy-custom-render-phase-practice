**read_fonts > tables > base**

# Module: tables::base

## Contents

**Structs**

- [`Axis`](#axis) - [Axis Table](https://learn.microsoft.com/en-us/typography/opentype/spec/base#axis-tables-horizaxis-and-vertaxis)
- [`Base`](#base) - The [BASE](https://learn.microsoft.com/en-us/typography/opentype/spec/base) (Baseline) table
- [`BaseCoordFormat1`](#basecoordformat1) - [BaseCoordFormat1](https://learn.microsoft.com/en-us/typography/opentype/spec/base#basecoord-format-1)
- [`BaseCoordFormat2`](#basecoordformat2) - [BaseCoordFormat2](https://learn.microsoft.com/en-us/typography/opentype/spec/base#basecoord-format-2)
- [`BaseCoordFormat3`](#basecoordformat3) - [BaseCoordFormat3](https://learn.microsoft.com/en-us/typography/opentype/spec/base#basecoord-format-3)
- [`BaseLangSysRecord`](#baselangsysrecord) - [BaseLangSysRecord](https://learn.microsoft.com/en-us/typography/opentype/spec/base#baselangsysrecord)
- [`BaseScript`](#basescript) - [BaseScript Table](https://learn.microsoft.com/en-us/typography/opentype/spec/base#basescript-table)
- [`BaseScriptList`](#basescriptlist) - [BaseScriptList Table](https://learn.microsoft.com/en-us/typography/opentype/spec/base#basescriptlist-table)
- [`BaseScriptRecord`](#basescriptrecord) - [BaseScriptRecord](https://learn.microsoft.com/en-us/typography/opentype/spec/base#basescriptrecord)
- [`BaseTagList`](#basetaglist) - [BaseTagList Table](https://learn.microsoft.com/en-us/typography/opentype/spec/base#basetaglist-table)
- [`BaseValues`](#basevalues) - [BaseValues](https://learn.microsoft.com/en-us/typography/opentype/spec/base#basevalues-table) table
- [`FeatMinMaxRecord`](#featminmaxrecord) - [FeatMinMaxRecord](https://learn.microsoft.com/en-us/typography/opentype/spec/base#baselangsysrecord)
- [`MinMax`](#minmax) - [MinMax](https://learn.microsoft.com/en-us/typography/opentype/spec/base#minmax-table) table

**Enums**

- [`BaseCoord`](#basecoord)

---

## read_fonts::tables::base::Axis

*Struct*

[Axis Table](https://learn.microsoft.com/en-us/typography/opentype/spec/base#axis-tables-horizaxis-and-vertaxis)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn base_tag_list_offset(self: &Self) -> Nullable<Offset16>` - Offset to BaseTagList table, from beginning of Axis table (may
- `fn base_tag_list(self: &Self) -> Option<Result<BaseTagList<'a>, ReadError>>` - Attempt to resolve [`base_tag_list_offset`][Self::base_tag_list_offset].
- `fn base_script_list_offset(self: &Self) -> Offset16` - Offset to BaseScriptList table, from beginning of Axis table
- `fn base_script_list(self: &Self) -> Result<BaseScriptList<'a>, ReadError>` - Attempt to resolve [`base_script_list_offset`][Self::base_script_list_offset].
- `fn base_tag_list_offset_byte_range(self: &Self) -> Range<usize>`
- `fn base_script_list_offset_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::base::Base

*Struct*

The [BASE](https://learn.microsoft.com/en-us/typography/opentype/spec/base) (Baseline) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> MajorMinor` - (major, minor) Version for the BASE table (1,0) or (1,1)
- `fn horiz_axis_offset(self: &Self) -> Nullable<Offset16>` - Offset to horizontal Axis table, from beginning of BASE table (may be NULL)
- `fn horiz_axis(self: &Self) -> Option<Result<Axis<'a>, ReadError>>` - Attempt to resolve [`horiz_axis_offset`][Self::horiz_axis_offset].
- `fn vert_axis_offset(self: &Self) -> Nullable<Offset16>` - Offset to vertical Axis table, from beginning of BASE table (may be NULL)
- `fn vert_axis(self: &Self) -> Option<Result<Axis<'a>, ReadError>>` - Attempt to resolve [`vert_axis_offset`][Self::vert_axis_offset].
- `fn item_var_store_offset(self: &Self) -> Option<Nullable<Offset32>>` - Offset to Item Variation Store table, from beginning of BASE table (may be null)
- `fn item_var_store(self: &Self) -> Option<Result<ItemVariationStore<'a>, ReadError>>` - Attempt to resolve [`item_var_store_offset`][Self::item_var_store_offset].
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn horiz_axis_offset_byte_range(self: &Self) -> Range<usize>`
- `fn vert_axis_offset_byte_range(self: &Self) -> Range<usize>`
- `fn item_var_store_offset_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::base::BaseCoord

*Enum*

**Generic Parameters:**
- 'a

**Variants:**
- `Format1(BaseCoordFormat1<'a>)`
- `Format2(BaseCoordFormat2<'a>)`
- `Format3(BaseCoordFormat3<'a>)`

**Methods:**

- `fn offset_data(self: &Self) -> FontData<'a>` - Return the `FontData` used to resolve offsets for this table.
- `fn base_coord_format(self: &Self) -> u16` - Format identifier — format = 1
- `fn coordinate(self: &Self) -> i16` - X or Y value, in design units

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



## read_fonts::tables::base::BaseCoordFormat1

*Struct*

[BaseCoordFormat1](https://learn.microsoft.com/en-us/typography/opentype/spec/base#basecoord-format-1)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn base_coord_format(self: &Self) -> u16` - Format identifier — format = 1
- `fn coordinate(self: &Self) -> i16` - X or Y value, in design units
- `fn base_coord_format_byte_range(self: &Self) -> Range<usize>`
- `fn coordinate_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::base::BaseCoordFormat2

*Struct*

[BaseCoordFormat2](https://learn.microsoft.com/en-us/typography/opentype/spec/base#basecoord-format-2)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn base_coord_format(self: &Self) -> u16` - Format identifier — format = 2
- `fn coordinate(self: &Self) -> i16` - X or Y value, in design units
- `fn reference_glyph(self: &Self) -> u16` - Glyph ID of control glyph
- `fn base_coord_point(self: &Self) -> u16` - Index of contour point on the reference glyph
- `fn base_coord_format_byte_range(self: &Self) -> Range<usize>`
- `fn coordinate_byte_range(self: &Self) -> Range<usize>`
- `fn reference_glyph_byte_range(self: &Self) -> Range<usize>`
- `fn base_coord_point_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::base::BaseCoordFormat3

*Struct*

[BaseCoordFormat3](https://learn.microsoft.com/en-us/typography/opentype/spec/base#basecoord-format-3)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn base_coord_format(self: &Self) -> u16` - Format identifier — format = 3
- `fn coordinate(self: &Self) -> i16` - X or Y value, in design units
- `fn device_offset(self: &Self) -> Nullable<Offset16>` - Offset to Device table (non-variable font) / Variation Index
- `fn device(self: &Self) -> Option<Result<DeviceOrVariationIndex<'a>, ReadError>>` - Attempt to resolve [`device_offset`][Self::device_offset].
- `fn base_coord_format_byte_range(self: &Self) -> Range<usize>`
- `fn coordinate_byte_range(self: &Self) -> Range<usize>`
- `fn device_offset_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::base::BaseLangSysRecord

*Struct*

[BaseLangSysRecord](https://learn.microsoft.com/en-us/typography/opentype/spec/base#baselangsysrecord)

**Fields:**
- `base_lang_sys_tag: BigEndian<Tag>` - 4-byte language system identification tag
- `min_max_offset: BigEndian<Offset16>` - Offset to MinMax table, from beginning of BaseScript table

**Methods:**

- `fn base_lang_sys_tag(self: &Self) -> Tag` - 4-byte language system identification tag
- `fn min_max_offset(self: &Self) -> Offset16` - Offset to MinMax table, from beginning of BaseScript table
- `fn min_max<'a>(self: &Self, data: FontData<'a>) -> Result<MinMax<'a>, ReadError>` - Offset to MinMax table, from beginning of BaseScript table

**Traits:** AnyBitPattern, FixedSize, Copy, Zeroable

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::tables::base::BaseScript

*Struct*

[BaseScript Table](https://learn.microsoft.com/en-us/typography/opentype/spec/base#basescript-table)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn base_values_offset(self: &Self) -> Nullable<Offset16>` - Offset to BaseValues table, from beginning of BaseScript table (may be NULL)
- `fn base_values(self: &Self) -> Option<Result<BaseValues<'a>, ReadError>>` - Attempt to resolve [`base_values_offset`][Self::base_values_offset].
- `fn default_min_max_offset(self: &Self) -> Nullable<Offset16>` - Offset to MinMax table, from beginning of BaseScript table (may be NULL)
- `fn default_min_max(self: &Self) -> Option<Result<MinMax<'a>, ReadError>>` - Attempt to resolve [`default_min_max_offset`][Self::default_min_max_offset].
- `fn base_lang_sys_count(self: &Self) -> u16` - Number of BaseLangSysRecords defined — may be zero (0)
- `fn base_lang_sys_records(self: &Self) -> &'a [BaseLangSysRecord]` - Array of BaseLangSysRecords, in alphabetical order by
- `fn base_values_offset_byte_range(self: &Self) -> Range<usize>`
- `fn default_min_max_offset_byte_range(self: &Self) -> Range<usize>`
- `fn base_lang_sys_count_byte_range(self: &Self) -> Range<usize>`
- `fn base_lang_sys_records_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::base::BaseScriptList

*Struct*

[BaseScriptList Table](https://learn.microsoft.com/en-us/typography/opentype/spec/base#basescriptlist-table)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn base_script_count(self: &Self) -> u16` - Number of BaseScriptRecords defined
- `fn base_script_records(self: &Self) -> &'a [BaseScriptRecord]` - Array of BaseScriptRecords, in alphabetical order by
- `fn base_script_count_byte_range(self: &Self) -> Range<usize>`
- `fn base_script_records_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::base::BaseScriptRecord

*Struct*

[BaseScriptRecord](https://learn.microsoft.com/en-us/typography/opentype/spec/base#basescriptrecord)

**Fields:**
- `base_script_tag: BigEndian<Tag>` - 4-byte script identification tag
- `base_script_offset: BigEndian<Offset16>` - Offset to BaseScript table, from beginning of BaseScriptList

**Methods:**

- `fn base_script_tag(self: &Self) -> Tag` - 4-byte script identification tag
- `fn base_script_offset(self: &Self) -> Offset16` - Offset to BaseScript table, from beginning of BaseScriptList
- `fn base_script<'a>(self: &Self, data: FontData<'a>) -> Result<BaseScript<'a>, ReadError>` - Offset to BaseScript table, from beginning of BaseScriptList

**Traits:** Copy, Zeroable, AnyBitPattern, FixedSize

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::tables::base::BaseTagList

*Struct*

[BaseTagList Table](https://learn.microsoft.com/en-us/typography/opentype/spec/base#basetaglist-table)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn base_tag_count(self: &Self) -> u16` - Number of baseline identification tags in this text direction
- `fn baseline_tags(self: &Self) -> &'a [BigEndian<Tag>]` - Array of 4-byte baseline identification tags — must be in
- `fn base_tag_count_byte_range(self: &Self) -> Range<usize>`
- `fn baseline_tags_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::base::BaseValues

*Struct*

[BaseValues](https://learn.microsoft.com/en-us/typography/opentype/spec/base#basevalues-table) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn default_baseline_index(self: &Self) -> u16` - Index number of default baseline for this script — equals
- `fn base_coord_count(self: &Self) -> u16` - Number of BaseCoord tables defined — should equal
- `fn base_coord_offsets(self: &Self) -> &'a [BigEndian<Offset16>]` - Array of offsets to BaseCoord tables, from beginning of
- `fn base_coords(self: &Self) -> ArrayOfOffsets<'a, BaseCoord<'a>, Offset16>` - A dynamically resolving wrapper for [`base_coord_offsets`][Self::base_coord_offsets].
- `fn default_baseline_index_byte_range(self: &Self) -> Range<usize>`
- `fn base_coord_count_byte_range(self: &Self) -> Range<usize>`
- `fn base_coord_offsets_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::base::FeatMinMaxRecord

*Struct*

[FeatMinMaxRecord](https://learn.microsoft.com/en-us/typography/opentype/spec/base#baselangsysrecord)

**Fields:**
- `feature_table_tag: BigEndian<Tag>` - 4-byte feature identification tag — must match feature tag in
- `min_coord_offset: BigEndian<Nullable<Offset16>>` - Offset to BaseCoord table that defines the minimum extent
- `max_coord_offset: BigEndian<Nullable<Offset16>>` - Offset to BaseCoord table that defines the maximum extent

**Methods:**

- `fn feature_table_tag(self: &Self) -> Tag` - 4-byte feature identification tag — must match feature tag in
- `fn min_coord_offset(self: &Self) -> Nullable<Offset16>` - Offset to BaseCoord table that defines the minimum extent
- `fn min_coord<'a>(self: &Self, data: FontData<'a>) -> Option<Result<BaseCoord<'a>, ReadError>>` - Offset to BaseCoord table that defines the minimum extent
- `fn max_coord_offset(self: &Self) -> Nullable<Offset16>` - Offset to BaseCoord table that defines the maximum extent
- `fn max_coord<'a>(self: &Self, data: FontData<'a>) -> Option<Result<BaseCoord<'a>, ReadError>>` - Offset to BaseCoord table that defines the maximum extent

**Traits:** AnyBitPattern, FixedSize, Copy, Zeroable

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::tables::base::MinMax

*Struct*

[MinMax](https://learn.microsoft.com/en-us/typography/opentype/spec/base#minmax-table) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn min_coord_offset(self: &Self) -> Nullable<Offset16>` - Offset to BaseCoord table that defines the minimum extent
- `fn min_coord(self: &Self) -> Option<Result<BaseCoord<'a>, ReadError>>` - Attempt to resolve [`min_coord_offset`][Self::min_coord_offset].
- `fn max_coord_offset(self: &Self) -> Nullable<Offset16>` - Offset to BaseCoord table that defines maximum extent value,
- `fn max_coord(self: &Self) -> Option<Result<BaseCoord<'a>, ReadError>>` - Attempt to resolve [`max_coord_offset`][Self::max_coord_offset].
- `fn feat_min_max_count(self: &Self) -> u16` - Number of FeatMinMaxRecords — may be zero (0)
- `fn feat_min_max_records(self: &Self) -> &'a [FeatMinMaxRecord]` - Array of FeatMinMaxRecords, in alphabetical order by
- `fn min_coord_offset_byte_range(self: &Self) -> Range<usize>`
- `fn max_coord_offset_byte_range(self: &Self) -> Range<usize>`
- `fn feat_min_max_count_byte_range(self: &Self) -> Range<usize>`
- `fn feat_min_max_records_byte_range(self: &Self) -> Range<usize>`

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



