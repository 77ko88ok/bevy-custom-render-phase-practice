**read_fonts > tables > avar**

# Module: tables::avar

## Contents

**Structs**

- [`Avar`](#avar) - The [avar (Axis Variations)](https://docs.microsoft.com/en-us/typography/opentype/spec/avar) table
- [`AxisValueMap`](#axisvaluemap) - [AxisValueMap](https://learn.microsoft.com/en-us/typography/opentype/spec/avar#table-formats) record
- [`SegmentMaps`](#segmentmaps) - [SegmentMaps](https://learn.microsoft.com/en-us/typography/opentype/spec/avar#table-formats) record

---

## read_fonts::tables::avar::Avar

*Struct*

The [avar (Axis Variations)](https://docs.microsoft.com/en-us/typography/opentype/spec/avar) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> MajorMinor` - Major version number of the axis variations table — set to 1 or 2.
- `fn axis_count(self: &Self) -> u16` - The number of variation axes for this font. This must be the same number as axisCount in the 'fvar' table.
- `fn axis_segment_maps(self: &Self) -> VarLenArray<'a, SegmentMaps<'a>>` - The segment maps array — one segment map for each axis, in the order of axes specified in the 'fvar' table.
- `fn axis_index_map_offset(self: &Self) -> Option<Nullable<Offset32>>` - Offset to DeltaSetIndexMap table (may be NULL).
- `fn axis_index_map(self: &Self) -> Option<Result<DeltaSetIndexMap<'a>, ReadError>>` - Attempt to resolve [`axis_index_map_offset`][Self::axis_index_map_offset].
- `fn var_store_offset(self: &Self) -> Option<Nullable<Offset32>>` - Offset to ItemVariationStore (may be NULL).
- `fn var_store(self: &Self) -> Option<Result<ItemVariationStore<'a>, ReadError>>` - Attempt to resolve [`var_store_offset`][Self::var_store_offset].
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn _reserved_byte_range(self: &Self) -> Range<usize>`
- `fn axis_count_byte_range(self: &Self) -> Range<usize>`
- `fn axis_segment_maps_byte_range(self: &Self) -> Range<usize>`
- `fn axis_index_map_offset_byte_range(self: &Self) -> Range<usize>`
- `fn var_store_offset_byte_range(self: &Self) -> Range<usize>`

**Traits:** TopLevelTable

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



## read_fonts::tables::avar::AxisValueMap

*Struct*

[AxisValueMap](https://learn.microsoft.com/en-us/typography/opentype/spec/avar#table-formats) record

**Fields:**
- `from_coordinate: BigEndian<F2Dot14>` - A normalized coordinate value obtained using default normalization.
- `to_coordinate: BigEndian<F2Dot14>` - The modified, normalized coordinate value.

**Methods:**

- `fn from_coordinate(self: &Self) -> F2Dot14` - A normalized coordinate value obtained using default normalization.
- `fn to_coordinate(self: &Self) -> F2Dot14` - The modified, normalized coordinate value.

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



## read_fonts::tables::avar::SegmentMaps

*Struct*

[SegmentMaps](https://learn.microsoft.com/en-us/typography/opentype/spec/avar#table-formats) record

**Generic Parameters:**
- 'a

**Fields:**
- `position_map_count: BigEndian<u16>` - The number of correspondence pairs for this axis.
- `axis_value_maps: &'a [AxisValueMap]` - The array of axis value map records for this axis.

**Methods:**

- `fn position_map_count(self: &Self) -> u16` - The number of correspondence pairs for this axis.
- `fn axis_value_maps(self: &Self) -> &'a [AxisValueMap]` - The array of axis value map records for this axis.
- `fn apply(self: &Self, coord: Fixed) -> Fixed` - Applies the piecewise linear mapping to the specified coordinate,

**Traits:** Eq, VarSize

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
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



