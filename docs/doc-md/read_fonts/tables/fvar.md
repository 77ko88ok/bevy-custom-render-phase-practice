**read_fonts > tables > fvar**

# Module: tables::fvar

## Contents

**Structs**

- [`AxisInstanceArrays`](#axisinstancearrays) - Shim table to handle combined axis and instance arrays.
- [`Fvar`](#fvar) - The [fvar (Font Variations)](https://docs.microsoft.com/en-us/typography/opentype/spec/fvar) table
- [`VariationAxisRecord`](#variationaxisrecord) - The [VariationAxisRecord](https://learn.microsoft.com/en-us/typography/opentype/spec/fvar#variationaxisrecord)

---

## read_fonts::tables::fvar::AxisInstanceArrays

*Struct*

Shim table to handle combined axis and instance arrays.

**Generic Parameters:**
- 'a

**Methods:**

- `fn read(data: FontData<'a>, axis_count: u16, instance_count: u16, instance_size: u16) -> Result<Self, ReadError>` - A constructor that requires additional arguments.
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn axes(self: &Self) -> &'a [VariationAxisRecord]` - Variation axis record array.
- `fn instances(self: &Self) -> ComputedArray<'a, InstanceRecord<'a>>` - Instance record array.
- `fn axes_byte_range(self: &Self) -> Range<usize>`
- `fn instances_byte_range(self: &Self) -> Range<usize>`

**Traits:** ReadArgs

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &(u16, u16, u16)) -> Result<Self, ReadError>`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::fvar::Fvar

*Struct*

The [fvar (Font Variations)](https://docs.microsoft.com/en-us/typography/opentype/spec/fvar) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> MajorMinor` - Major version number of the font variations table — set to 1.
- `fn axis_instance_arrays_offset(self: &Self) -> Offset16` - Offset in bytes from the beginning of the table to the start of the VariationAxisRecord array. The
- `fn axis_instance_arrays(self: &Self) -> Result<AxisInstanceArrays<'a>, ReadError>` - Attempt to resolve [`axis_instance_arrays_offset`][Self::axis_instance_arrays_offset].
- `fn axis_count(self: &Self) -> u16` - The number of variation axes in the font (the number of records in the axes array).
- `fn axis_size(self: &Self) -> u16` - The size in bytes of each VariationAxisRecord — set to 20 (0x0014) for this version.
- `fn instance_count(self: &Self) -> u16` - The number of named instances defined in the font (the number of records in the instances array).
- `fn instance_size(self: &Self) -> u16` - The size in bytes of each InstanceRecord — set to either axisCount * sizeof(Fixed) + 4, or to axisCount * sizeof(Fixed) + 6.
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn axis_instance_arrays_offset_byte_range(self: &Self) -> Range<usize>`
- `fn _reserved_byte_range(self: &Self) -> Range<usize>`
- `fn axis_count_byte_range(self: &Self) -> Range<usize>`
- `fn axis_size_byte_range(self: &Self) -> Range<usize>`
- `fn instance_count_byte_range(self: &Self) -> Range<usize>`
- `fn instance_size_byte_range(self: &Self) -> Range<usize>`
- `fn axes(self: &Self) -> Result<&'a [VariationAxisRecord], ReadError>` - Returns the array of variation axis records.
- `fn instances(self: &Self) -> Result<ComputedArray<'a, InstanceRecord<'a>>, ReadError>` - Returns the array of instance records.
- `fn user_to_normalized<impl IntoIterator<Item = (Tag, Fixed)>>(self: &Self, avar: Option<&Avar>, user_coords: impl Trait, normalized_coords: & mut [F2Dot14])` - Converts user space coordinates provided by an unordered iterator

**Traits:** TopLevelTable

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



## read_fonts::tables::fvar::VariationAxisRecord

*Struct*

The [VariationAxisRecord](https://learn.microsoft.com/en-us/typography/opentype/spec/fvar#variationaxisrecord)

**Fields:**
- `axis_tag: BigEndian<Tag>` - Tag identifying the design variation for the axis.
- `min_value: BigEndian<Fixed>` - The minimum coordinate value for the axis.
- `default_value: BigEndian<Fixed>` - The default coordinate value for the axis.
- `max_value: BigEndian<Fixed>` - The maximum coordinate value for the axis.
- `flags: BigEndian<u16>` - Axis qualifiers — see details below.
- `axis_name_id: BigEndian<NameId>` - The name ID for entries in the 'name' table that provide a display name for this axis.

**Methods:**

- `fn axis_tag(self: &Self) -> Tag` - Tag identifying the design variation for the axis.
- `fn min_value(self: &Self) -> Fixed` - The minimum coordinate value for the axis.
- `fn default_value(self: &Self) -> Fixed` - The default coordinate value for the axis.
- `fn max_value(self: &Self) -> Fixed` - The maximum coordinate value for the axis.
- `fn flags(self: &Self) -> u16` - Axis qualifiers — see details below.
- `fn axis_name_id(self: &Self) -> NameId` - The name ID for entries in the 'name' table that provide a display name for this axis.
- `fn normalize(self: &Self, value: Fixed) -> Fixed` - Returns a normalized coordinate for the given value.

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



