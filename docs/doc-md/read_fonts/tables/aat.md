**read_fonts > tables > aat**

# Module: tables::aat

## Contents

**Modules**

- [`class`](#class) - Predefined classes.

**Structs**

- [`ClassSubtable`](#classsubtable) - Maps the glyph indexes of your font into classes.
- [`ExtendedStateTable`](#extendedstatetable)
- [`Lookup0`](#lookup0) - Simple array format. The lookup data is an array of lookup values, indexed
- [`Lookup10`](#lookup10) - Trimmed array format. The lookup data is a simple trimmed array
- [`Lookup2`](#lookup2) - Segment single format. Each non-overlapping segment has a single lookup
- [`Lookup4`](#lookup4) - Segment array format. A segment mapping is performed (as with Format 2),
- [`Lookup6`](#lookup6) - Single table format. The lookup data is a sorted list of
- [`Lookup8`](#lookup8) - Trimmed array format. The lookup data is a simple trimmed array
- [`LookupSegment2`](#lookupsegment2) - Lookup segment for format 2.
- [`LookupSegment4`](#lookupsegment4) - Lookup segment for format 4.
- [`LookupSingle`](#lookupsingle) - Lookup single record for format 6.
- [`NoPayload`](#nopayload) - Empty data type for a state table entry with no payload.
- [`RawBytes`](#rawbytes) - Used for the `state_array` and `entry_table` fields in [`StateHeader`].
- [`RawWords`](#rawwords) - Used for the `state_array` in [`StxHeader`].
- [`StateEntry`](#stateentry) - Entry in an (extended) state table.
- [`StateHeader`](#stateheader) - Header for a state table.
- [`StateTable`](#statetable) - Table for driving a finite state machine for layout.
- [`StxHeader`](#stxheader) - Header for an extended state table.
- [`TypedLookup`](#typedlookup)

**Enums**

- [`Lookup`](#lookup) - Lookup tables provide a way of looking up information about a glyph index.

**Traits**

- [`LookupValue`](#lookupvalue) - Trait for values that can be read from lookup tables.

**Type Aliases**

- [`LookupGlyphId`](#lookupglyphid)
- [`LookupU16`](#lookupu16)
- [`LookupU32`](#lookupu32)

---

## read_fonts::tables::aat::ClassSubtable

*Struct*

Maps the glyph indexes of your font into classes.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn first_glyph(self: &Self) -> u16` - Glyph index of the first glyph in the class table.
- `fn n_glyphs(self: &Self) -> u16` - Number of glyphs in class table.
- `fn class_array(self: &Self) -> &'a [u8]` - The class codes (indexed by glyph index minus firstGlyph). Class codes
- `fn first_glyph_byte_range(self: &Self) -> Range<usize>`
- `fn n_glyphs_byte_range(self: &Self) -> Range<usize>`
- `fn class_array_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::aat::ExtendedStateTable

*Struct*

**Generic Parameters:**
- 'a
- T

**Fields:**
- `n_classes: usize`
- `class_table: LookupU16<'a>`

**Methods:**

- `fn class(self: &Self, glyph_id: GlyphId) -> Result<u16, ReadError>` - Returns the class table entry for the given glyph identifier.
- `fn entry(self: &Self, state: u16, class: u16) -> Result<StateEntry<T>, ReadError>` - Returns the entry for the given state and class.

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::aat::Lookup

*Enum*

Lookup tables provide a way of looking up information about a glyph index.
The different cmap subtable formats.

**Generic Parameters:**
- 'a

**Variants:**
- `Format0(Lookup0<'a>)`
- `Format2(Lookup2<'a>)`
- `Format4(Lookup4<'a>)`
- `Format6(Lookup6<'a>)`
- `Format8(Lookup8<'a>)`
- `Format10(Lookup10<'a>)`

**Methods:**

- `fn offset_data(self: &Self) -> FontData<'a>` - Return the `FontData` used to resolve offsets for this table.
- `fn format(self: &Self) -> u16` - Format number is set to 0.
- `fn value<T>(self: &Self, index: u16) -> Result<T, ReadError>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::aat::Lookup0

*Struct*

Simple array format. The lookup data is an array of lookup values, indexed
by glyph index.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format number is set to 0.
- `fn values_data(self: &Self) -> &'a [u8]` - Values, indexed by glyph index.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn values_data_byte_range(self: &Self) -> Range<usize>`
- `fn values<T>(self: &Self) -> Result<&[BigEndian<T>], ReadError>`
- `fn value<T>(self: &Self, index: u16) -> Result<T, ReadError>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::aat::Lookup10

*Struct*

Trimmed array format. The lookup data is a simple trimmed array
indexed by glyph index.

**Generic Parameters:**
- 'a

**Methods:**

- `fn value<T>(self: &Self, index: u16) -> Result<T, ReadError>`
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format number is set to 10.
- `fn unit_size(self: &Self) -> u16` - Size of a lookup unit for this lookup table in bytes. Allowed values
- `fn first_glyph(self: &Self) -> u16` - First glyph index included in the trimmed array.
- `fn glyph_count(self: &Self) -> u16` - Total number of glyphs (equivalent to the last glyph minus the value
- `fn values_data(self: &Self) -> &'a [u8]` - The lookup values (indexed by the glyph index minus the value of
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn unit_size_byte_range(self: &Self) -> Range<usize>`
- `fn first_glyph_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_count_byte_range(self: &Self) -> Range<usize>`
- `fn values_data_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::aat::Lookup2

*Struct*

Segment single format. Each non-overlapping segment has a single lookup
value that applies to all glyphs in the segment. A segment is defined as
a contiguous range of glyph indexes.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format number is set to 2.
- `fn unit_size(self: &Self) -> u16` - Size of a lookup unit for this search in bytes.
- `fn n_units(self: &Self) -> u16` - Number of units of the preceding size to be searched.
- `fn search_range(self: &Self) -> u16` - The value of unitSize times the largest power of 2 that is less than or equal to the value of nUnits.
- `fn entry_selector(self: &Self) -> u16` - The log base 2 of the largest power of 2 less than or equal to the value of nUnits.
- `fn range_shift(self: &Self) -> u16` - The value of unitSize times the difference of the value of nUnits minus the largest power of 2 less than or equal to the value of nUnits.
- `fn segments_data(self: &Self) -> &'a [u8]` - Segments.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn unit_size_byte_range(self: &Self) -> Range<usize>`
- `fn n_units_byte_range(self: &Self) -> Range<usize>`
- `fn search_range_byte_range(self: &Self) -> Range<usize>`
- `fn entry_selector_byte_range(self: &Self) -> Range<usize>`
- `fn range_shift_byte_range(self: &Self) -> Range<usize>`
- `fn segments_data_byte_range(self: &Self) -> Range<usize>`
- `fn value<T>(self: &Self, index: u16) -> Result<T, ReadError>`
- `fn segments<T>(self: &Self) -> Result<&[LookupSegment2<T>], ReadError>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::aat::Lookup4

*Struct*

Segment array format. A segment mapping is performed (as with Format 2),
but instead of a single lookup value for all the glyphs in the segment,
each glyph in the segment gets its own separate lookup value.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format number is set to 4.
- `fn unit_size(self: &Self) -> u16` - Size of a lookup unit for this search in bytes.
- `fn n_units(self: &Self) -> u16` - Number of units of the preceding size to be searched.
- `fn search_range(self: &Self) -> u16` - The value of unitSize times the largest power of 2 that is less than or equal to the value of nUnits.
- `fn entry_selector(self: &Self) -> u16` - The log base 2 of the largest power of 2 less than or equal to the value of nUnits.
- `fn range_shift(self: &Self) -> u16` - The value of unitSize times the difference of the value of nUnits minus the largest power of 2 less than or equal to the value of nUnits.
- `fn segments(self: &Self) -> &'a [LookupSegment4]` - Segments.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn unit_size_byte_range(self: &Self) -> Range<usize>`
- `fn n_units_byte_range(self: &Self) -> Range<usize>`
- `fn search_range_byte_range(self: &Self) -> Range<usize>`
- `fn entry_selector_byte_range(self: &Self) -> Range<usize>`
- `fn range_shift_byte_range(self: &Self) -> Range<usize>`
- `fn segments_byte_range(self: &Self) -> Range<usize>`
- `fn value<T>(self: &Self, index: u16) -> Result<T, ReadError>`
- `fn segment_values<T>(self: &Self, segment: usize) -> Result<&[BigEndian<T>], ReadError>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::aat::Lookup6

*Struct*

Single table format. The lookup data is a sorted list of
<glyph index,lookup value> pairs.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format number is set to 6.
- `fn unit_size(self: &Self) -> u16` - Size of a lookup unit for this search in bytes.
- `fn n_units(self: &Self) -> u16` - Number of units of the preceding size to be searched.
- `fn search_range(self: &Self) -> u16` - The value of unitSize times the largest power of 2 that is less than or equal to the value of nUnits.
- `fn entry_selector(self: &Self) -> u16` - The log base 2 of the largest power of 2 less than or equal to the value of nUnits.
- `fn range_shift(self: &Self) -> u16` - The value of unitSize times the difference of the value of nUnits minus the largest power of 2 less than or equal to the value of nUnits.
- `fn entries_data(self: &Self) -> &'a [u8]` - Values, indexed by glyph index.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn unit_size_byte_range(self: &Self) -> Range<usize>`
- `fn n_units_byte_range(self: &Self) -> Range<usize>`
- `fn search_range_byte_range(self: &Self) -> Range<usize>`
- `fn entry_selector_byte_range(self: &Self) -> Range<usize>`
- `fn range_shift_byte_range(self: &Self) -> Range<usize>`
- `fn entries_data_byte_range(self: &Self) -> Range<usize>`
- `fn value<T>(self: &Self, index: u16) -> Result<T, ReadError>`
- `fn entries<T>(self: &Self) -> Result<&[LookupSingle<T>], ReadError>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::aat::Lookup8

*Struct*

Trimmed array format. The lookup data is a simple trimmed array
indexed by glyph index.

**Generic Parameters:**
- 'a

**Methods:**

- `fn value<T>(self: &Self, index: u16) -> Result<T, ReadError>`
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format number is set to 8.
- `fn first_glyph(self: &Self) -> u16` - First glyph index included in the trimmed array.
- `fn glyph_count(self: &Self) -> u16` - Total number of glyphs (equivalent to the last glyph minus the value
- `fn value_array(self: &Self) -> &'a [BigEndian<u16>]` - The lookup values (indexed by the glyph index minus the value of
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn first_glyph_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_count_byte_range(self: &Self) -> Range<usize>`
- `fn value_array_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::aat::LookupGlyphId

*Type Alias*: `TypedLookup<'a, GlyphId16>`



## read_fonts::tables::aat::LookupSegment2

*Struct*

Lookup segment for format 2.

**Generic Parameters:**
- T

**Fields:**
- `last_glyph: BigEndian<u16>` - Last glyph index in this segment.
- `first_glyph: BigEndian<u16>` - First glyph index in this segment.
- `value: BigEndian<T>` - The lookup value.

**Traits:** Copy, AnyBitPattern, FixedSize, Zeroable

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::aat::LookupSegment4

*Struct*

Lookup segment for format 4.

**Fields:**
- `last_glyph: BigEndian<u16>` - Last glyph index in this segment.
- `first_glyph: BigEndian<u16>` - First glyph index in this segment.
- `value_offset: BigEndian<u16>` - A 16-bit offset from the start of the table to the data.

**Methods:**

- `fn last_glyph(self: &Self) -> u16` - Last glyph index in this segment.
- `fn first_glyph(self: &Self) -> u16` - First glyph index in this segment.
- `fn value_offset(self: &Self) -> u16` - A 16-bit offset from the start of the table to the data.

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



## read_fonts::tables::aat::LookupSingle

*Struct*

Lookup single record for format 6.

**Generic Parameters:**
- T

**Fields:**
- `glyph: BigEndian<u16>` - The glyph index.
- `value: BigEndian<T>` - The lookup value.

**Traits:** FixedSize, Zeroable, Copy, AnyBitPattern

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::aat::LookupU16

*Type Alias*: `TypedLookup<'a, u16>`



## read_fonts::tables::aat::LookupU32

*Type Alias*: `TypedLookup<'a, u32>`



## read_fonts::tables::aat::LookupValue

*Trait*

Trait for values that can be read from lookup tables.

**Methods:**

- `from_u16`
- `from_u32`



## read_fonts::tables::aat::NoPayload

*Struct*

Empty data type for a state table entry with no payload.

Note: this type is only intended for use as the type parameter for
`StateEntry`. The inner field is private and this type cannot be
constructed outside of this module.

**Tuple Struct**: `()`

**Traits:** FixedSize, Zeroable, Copy, AnyBitPattern

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::tables::aat::RawBytes

*Struct*

Used for the `state_array` and `entry_table` fields in [`StateHeader`].

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn data(self: &Self) -> &'a [u8]`
- `fn data_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::aat::RawWords

*Struct*

Used for the `state_array` in [`StxHeader`].

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn data(self: &Self) -> &'a [BigEndian<u16>]`
- `fn data_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::aat::StateEntry

*Struct*

Entry in an (extended) state table.

**Generic Parameters:**
- T

**Fields:**
- `new_state: u16` - Index of the next state.
- `flags: u16` - Flag values are table specific.
- `payload: T` - Payload is table specific.

**Traits:** FixedSize

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::tables::aat::StateHeader

*Struct*

Header for a state table.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn state_size(self: &Self) -> u16` - Size of a state, in bytes. The size is limited to 8 bits, although the
- `fn class_table_offset(self: &Self) -> Offset16` - Byte offset from the beginning of the state table to the class subtable.
- `fn class_table(self: &Self) -> Result<ClassSubtable<'a>, ReadError>` - Attempt to resolve [`class_table_offset`][Self::class_table_offset].
- `fn state_array_offset(self: &Self) -> Offset16` - Byte offset from the beginning of the state table to the state array.
- `fn state_array(self: &Self) -> Result<RawBytes<'a>, ReadError>` - Attempt to resolve [`state_array_offset`][Self::state_array_offset].
- `fn entry_table_offset(self: &Self) -> Offset16` - Byte offset from the beginning of the state table to the entry subtable.
- `fn entry_table(self: &Self) -> Result<RawBytes<'a>, ReadError>` - Attempt to resolve [`entry_table_offset`][Self::entry_table_offset].
- `fn state_size_byte_range(self: &Self) -> Range<usize>`
- `fn class_table_offset_byte_range(self: &Self) -> Range<usize>`
- `fn state_array_offset_byte_range(self: &Self) -> Range<usize>`
- `fn entry_table_offset_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::aat::StateTable

*Struct*

Table for driving a finite state machine for layout.

The input to the state machine consists of the current state
and a glyph class. The output is an [entry](StateEntry) containing
the next state and a payload that is dependent on the type of
layout action being performed.

See <https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6Tables.html#StateHeader>
for more detail.

**Generic Parameters:**
- 'a

**Fields:**
- `header: StateHeader<'a>`

**Methods:**

- `fn class(self: &Self, glyph_id: GlyphId16) -> Result<u8, ReadError>` - Returns the class table entry for the given glyph identifier.
- `fn entry(self: &Self, state: u16, class: u8) -> Result<StateEntry, ReadError>` - Returns the entry for the given state and class.
- `fn read_value<T>(self: &Self, offset: usize) -> Result<T, ReadError>` - Reads scalar values that are referenced from state table entries.

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::aat::StxHeader

*Struct*

Header for an extended state table.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn n_classes(self: &Self) -> u32` - Number of classes, which is the number of 16-bit entry indices in a single line in the state array.
- `fn class_table_offset(self: &Self) -> Offset32` - Byte offset from the beginning of the state table to the class subtable.
- `fn class_table(self: &Self) -> Result<LookupU16<'a>, ReadError>` - Attempt to resolve [`class_table_offset`][Self::class_table_offset].
- `fn state_array_offset(self: &Self) -> Offset32` - Byte offset from the beginning of the state table to the state array.
- `fn state_array(self: &Self) -> Result<RawWords<'a>, ReadError>` - Attempt to resolve [`state_array_offset`][Self::state_array_offset].
- `fn entry_table_offset(self: &Self) -> Offset32` - Byte offset from the beginning of the state table to the entry subtable.
- `fn entry_table(self: &Self) -> Result<RawBytes<'a>, ReadError>` - Attempt to resolve [`entry_table_offset`][Self::entry_table_offset].
- `fn n_classes_byte_range(self: &Self) -> Range<usize>`
- `fn class_table_offset_byte_range(self: &Self) -> Range<usize>`
- `fn state_array_offset_byte_range(self: &Self) -> Range<usize>`
- `fn entry_table_offset_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::aat::TypedLookup

*Struct*

**Generic Parameters:**
- 'a
- T

**Fields:**
- `lookup: Lookup<'a>`

**Methods:**

- `fn value(self: &Self, index: u16) -> Result<T, ReadError>` - Returns the value associated with the given index.

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## Module: class

Predefined classes.

See <https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6Tables.html>



