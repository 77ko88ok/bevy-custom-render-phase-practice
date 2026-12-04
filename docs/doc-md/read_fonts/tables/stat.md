**read_fonts > tables > stat**

# Module: tables::stat

## Contents

**Structs**

- [`AxisRecord`](#axisrecord) - [Axis Records](https://docs.microsoft.com/en-us/typography/opentype/spec/stat#axis-records)
- [`AxisValueArray`](#axisvaluearray) - An array of [AxisValue] tables.
- [`AxisValueFormat1`](#axisvalueformat1) - [Axis value table format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/stat#axis-value-table-format-1)
- [`AxisValueFormat2`](#axisvalueformat2) - [Axis value table format 2](https://docs.microsoft.com/en-us/typography/opentype/spec/stat#axis-value-table-format-2)
- [`AxisValueFormat3`](#axisvalueformat3) - [Axis value table format 3](https://docs.microsoft.com/en-us/typography/opentype/spec/stat#axis-value-table-format-3)
- [`AxisValueFormat4`](#axisvalueformat4) - [Axis value table format 4](https://docs.microsoft.com/en-us/typography/opentype/spec/stat#axis-value-table-format-4)
- [`AxisValueRecord`](#axisvaluerecord) - Part of [AxisValueFormat4]
- [`AxisValueTableFlags`](#axisvaluetableflags) - [Axis value table flags](https://docs.microsoft.com/en-us/typography/opentype/spec/stat#flags).
- [`Stat`](#stat) - [STAT](https://docs.microsoft.com/en-us/typography/opentype/spec/stat) (Style Attributes Table)

**Enums**

- [`AxisValue`](#axisvalue) - [Axis Value Tables](https://docs.microsoft.com/en-us/typography/opentype/spec/stat#axis-value-tables)

---

## read_fonts::tables::stat::AxisRecord

*Struct*

[Axis Records](https://docs.microsoft.com/en-us/typography/opentype/spec/stat#axis-records)

**Fields:**
- `axis_tag: BigEndian<Tag>` - A tag identifying the axis of design variation.
- `axis_name_id: BigEndian<NameId>` - The name ID for entries in the 'name' table that provide a
- `axis_ordering: BigEndian<u16>` - A value that applications can use to determine primary sorting

**Methods:**

- `fn axis_tag(self: &Self) -> Tag` - A tag identifying the axis of design variation.
- `fn axis_name_id(self: &Self) -> NameId` - The name ID for entries in the 'name' table that provide a
- `fn axis_ordering(self: &Self) -> u16` - A value that applications can use to determine primary sorting

**Traits:** Zeroable, AnyBitPattern, FixedSize, Copy, Eq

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



## read_fonts::tables::stat::AxisValue

*Enum*

[Axis Value Tables](https://docs.microsoft.com/en-us/typography/opentype/spec/stat#axis-value-tables)

**Generic Parameters:**
- 'a

**Variants:**
- `Format1(AxisValueFormat1<'a>)`
- `Format2(AxisValueFormat2<'a>)`
- `Format3(AxisValueFormat3<'a>)`
- `Format4(AxisValueFormat4<'a>)`

**Methods:**

- `fn value(self: &Self) -> Option<Fixed>` - Returns axis value for format 1, 2 and 3 axis value tables
- `fn linked_value(self: &Self) -> Option<Fixed>` - Returns linked value for format 3 axis value tables
- `fn axis_index(self: &Self) -> Option<u16>` - Returns axis index for format 1, 2 and 3 axis value tables
- `fn offset_data(self: &Self) -> FontData<'a>` - Return the `FontData` used to resolve offsets for this table.
- `fn format(self: &Self) -> u16` - Format identifier — set to 1.
- `fn flags(self: &Self) -> AxisValueTableFlags` - Flags — see below for details.
- `fn value_name_id(self: &Self) -> NameId` - The name ID for entries in the 'name' table that provide a

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::stat::AxisValueArray

*Struct*

An array of [AxisValue] tables.

**Generic Parameters:**
- 'a

**Methods:**

- `fn read(data: FontData<'a>, axis_value_count: u16) -> Result<Self, ReadError>` - A constructor that requires additional arguments.
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn axis_value_offsets(self: &Self) -> &'a [BigEndian<Offset16>]` - Array of offsets to axis value tables, in bytes from the start
- `fn axis_values(self: &Self) -> ArrayOfOffsets<'a, AxisValue<'a>, Offset16>` - A dynamically resolving wrapper for [`axis_value_offsets`][Self::axis_value_offsets].
- `fn axis_value_offsets_byte_range(self: &Self) -> Range<usize>`

**Traits:** ReadArgs

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &u16) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::stat::AxisValueFormat1

*Struct*

[Axis value table format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/stat#axis-value-table-format-1)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format identifier — set to 1.
- `fn axis_index(self: &Self) -> u16` - Zero-base index into the axis record array identifying the axis
- `fn flags(self: &Self) -> AxisValueTableFlags` - Flags — see below for details.
- `fn value_name_id(self: &Self) -> NameId` - The name ID for entries in the 'name' table that provide a
- `fn value(self: &Self) -> Fixed` - A numeric value for this attribute value.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn axis_index_byte_range(self: &Self) -> Range<usize>`
- `fn flags_byte_range(self: &Self) -> Range<usize>`
- `fn value_name_id_byte_range(self: &Self) -> Range<usize>`
- `fn value_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::stat::AxisValueFormat2

*Struct*

[Axis value table format 2](https://docs.microsoft.com/en-us/typography/opentype/spec/stat#axis-value-table-format-2)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format identifier — set to 2.
- `fn axis_index(self: &Self) -> u16` - Zero-base index into the axis record array identifying the axis
- `fn flags(self: &Self) -> AxisValueTableFlags` - Flags — see below for details.
- `fn value_name_id(self: &Self) -> NameId` - The name ID for entries in the 'name' table that provide a
- `fn nominal_value(self: &Self) -> Fixed` - A nominal numeric value for this attribute value.
- `fn range_min_value(self: &Self) -> Fixed` - The minimum value for a range associated with the specified
- `fn range_max_value(self: &Self) -> Fixed` - The maximum value for a range associated with the specified
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn axis_index_byte_range(self: &Self) -> Range<usize>`
- `fn flags_byte_range(self: &Self) -> Range<usize>`
- `fn value_name_id_byte_range(self: &Self) -> Range<usize>`
- `fn nominal_value_byte_range(self: &Self) -> Range<usize>`
- `fn range_min_value_byte_range(self: &Self) -> Range<usize>`
- `fn range_max_value_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::stat::AxisValueFormat3

*Struct*

[Axis value table format 3](https://docs.microsoft.com/en-us/typography/opentype/spec/stat#axis-value-table-format-3)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format identifier — set to 3.
- `fn axis_index(self: &Self) -> u16` - Zero-base index into the axis record array identifying the axis
- `fn flags(self: &Self) -> AxisValueTableFlags` - Flags — see below for details.
- `fn value_name_id(self: &Self) -> NameId` - The name ID for entries in the 'name' table that provide a
- `fn value(self: &Self) -> Fixed` - A numeric value for this attribute value.
- `fn linked_value(self: &Self) -> Fixed` - The numeric value for a style-linked mapping from this value.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn axis_index_byte_range(self: &Self) -> Range<usize>`
- `fn flags_byte_range(self: &Self) -> Range<usize>`
- `fn value_name_id_byte_range(self: &Self) -> Range<usize>`
- `fn value_byte_range(self: &Self) -> Range<usize>`
- `fn linked_value_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::stat::AxisValueFormat4

*Struct*

[Axis value table format 4](https://docs.microsoft.com/en-us/typography/opentype/spec/stat#axis-value-table-format-4)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format identifier — set to 4.
- `fn axis_count(self: &Self) -> u16` - The total number of axes contributing to this axis-values
- `fn flags(self: &Self) -> AxisValueTableFlags` - Flags — see below for details.
- `fn value_name_id(self: &Self) -> NameId` - The name ID for entries in the 'name' table that provide a
- `fn axis_values(self: &Self) -> &'a [AxisValueRecord]` - Array of AxisValue records that provide the combination of axis
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn axis_count_byte_range(self: &Self) -> Range<usize>`
- `fn flags_byte_range(self: &Self) -> Range<usize>`
- `fn value_name_id_byte_range(self: &Self) -> Range<usize>`
- `fn axis_values_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::stat::AxisValueRecord

*Struct*

Part of [AxisValueFormat4]

**Fields:**
- `axis_index: BigEndian<u16>` - Zero-base index into the axis record array identifying the axis
- `value: BigEndian<Fixed>` - A numeric value for this attribute value.

**Methods:**

- `fn axis_index(self: &Self) -> u16` - Zero-base index into the axis record array identifying the axis
- `fn value(self: &Self) -> Fixed` - A numeric value for this attribute value.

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



## read_fonts::tables::stat::AxisValueTableFlags

*Struct*

[Axis value table flags](https://docs.microsoft.com/en-us/typography/opentype/spec/stat#flags).

**Methods:**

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

**Traits:** AnyBitPattern, Copy, Eq, Zeroable

**Trait Implementations:**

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
- **BitOr**
  - `fn bitor(self: Self, other: AxisValueTableFlags) -> Self` - Returns the union of the two sets of flags.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - Disables all flags disabled in the set.



## read_fonts::tables::stat::Stat

*Struct*

[STAT](https://docs.microsoft.com/en-us/typography/opentype/spec/stat) (Style Attributes Table)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> MajorMinor` - Major/minor version number. Set to 1.2 for new fonts.
- `fn design_axis_size(self: &Self) -> u16` - The size in bytes of each axis record.
- `fn design_axis_count(self: &Self) -> u16` - The number of axis records. In a font with an 'fvar' table,
- `fn design_axes_offset(self: &Self) -> Offset32` - Offset in bytes from the beginning of the STAT table to the
- `fn design_axes(self: &Self) -> Result<&'a [AxisRecord], ReadError>` - Attempt to resolve [`design_axes_offset`][Self::design_axes_offset].
- `fn axis_value_count(self: &Self) -> u16` - The number of axis value tables.
- `fn offset_to_axis_value_offsets(self: &Self) -> Nullable<Offset32>` - Offset in bytes from the beginning of the STAT table to the
- `fn offset_to_axis_values(self: &Self) -> Option<Result<AxisValueArray<'a>, ReadError>>` - Attempt to resolve [`offset_to_axis_value_offsets`][Self::offset_to_axis_value_offsets].
- `fn elided_fallback_name_id(self: &Self) -> Option<NameId>` - Name ID used as fallback when projection of names into a
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn design_axis_size_byte_range(self: &Self) -> Range<usize>`
- `fn design_axis_count_byte_range(self: &Self) -> Range<usize>`
- `fn design_axes_offset_byte_range(self: &Self) -> Range<usize>`
- `fn axis_value_count_byte_range(self: &Self) -> Range<usize>`
- `fn offset_to_axis_value_offsets_byte_range(self: &Self) -> Range<usize>`
- `fn elided_fallback_name_id_byte_range(self: &Self) -> Range<usize>`

**Traits:** TopLevelTable

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



