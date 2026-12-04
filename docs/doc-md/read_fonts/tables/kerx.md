**read_fonts > tables > kerx**

# Module: tables::kerx

## Contents

**Structs**

- [`Kerx`](#kerx) - The [kerx (Extended Kerning)](https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6morx.html) table.
- [`Subtable`](#subtable) - A subtable in a `kerx` table.
- [`Subtable0`](#subtable0) - The type 0 `kerx` subtable.
- [`Subtable0Pair`](#subtable0pair) - The type 0 `kerx` subtable kerning record.
- [`Subtable1`](#subtable1) - The type 1 `kerx` subtable.
- [`Subtable2`](#subtable2) - The type 2 `kerx` subtable.
- [`Subtable4`](#subtable4) - The type 4 `kerx` subtable.

**Enums**

- [`Subtable4Actions`](#subtable4actions) - Actions for the type 4 `kerx` subtable.
- [`Subtable6`](#subtable6) - The type 6 `kerx` subtable.
- [`SubtableKind`](#subtablekind) - The various `kerx` subtable formats.

---

## read_fonts::tables::kerx::Kerx

*Struct*

The [kerx (Extended Kerning)](https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6morx.html) table.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> u16` - The version number of the extended kerning table (currently 2, 3, or 4)
- `fn n_tables(self: &Self) -> u32` - The number of subtables included in the extended kerning table.
- `fn subtables(self: &Self) -> VarLenArray<'a, Subtable<'a>>`
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn padding_byte_range(self: &Self) -> Range<usize>`
- `fn n_tables_byte_range(self: &Self) -> Range<usize>`
- `fn subtables_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::kerx::Subtable

*Struct*

A subtable in a `kerx` table.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn length(self: &Self) -> u32` - The length of this subtable in bytes, including this header.
- `fn coverage(self: &Self) -> u32` - Circumstances under which this table is used.
- `fn tuple_count(self: &Self) -> u32` - The tuple count. This value is only used with variation fonts and should be 0 for all other fonts. The subtable's tupleCount will be ignored if the 'kerx' table version is less than 4.
- `fn data(self: &Self) -> &'a [u8]` - Subtable specific data.
- `fn length_byte_range(self: &Self) -> Range<usize>`
- `fn coverage_byte_range(self: &Self) -> Range<usize>`
- `fn tuple_count_byte_range(self: &Self) -> Range<usize>`
- `fn data_byte_range(self: &Self) -> Range<usize>`
- `fn is_vertical(self: &Self) -> bool` - True if the table has vertical kerning values.
- `fn is_horizontal(self: &Self) -> bool` - True if the table has horizontal kerning values.
- `fn is_cross_stream(self: &Self) -> bool` - True if the table has cross-stream kerning values.
- `fn is_variable(self: &Self) -> bool` - True if the table has variation kerning values.
- `fn process_direction(self: &Self) -> bool` - Process direction flag. If clear, process the glyphs forwards,
- `fn kind(self: &Self) -> Result<SubtableKind<'a>, ReadError>` - Returns an enum representing the actual subtable data.

**Traits:** VarSize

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



## read_fonts::tables::kerx::Subtable0

*Struct*

The type 0 `kerx` subtable.

**Generic Parameters:**
- 'a

**Methods:**

- `fn kerning(self: &Self, left: GlyphId, right: GlyphId) -> Option<i32>` - Returns the kerning adjustment for the given pair.
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn n_pairs(self: &Self) -> u32` - The number of kerning pairs in this subtable.
- `fn search_range(self: &Self) -> u32` - The largest power of two less than or equal to the value of nPairs, multiplied by the size in bytes of an entry in the subtable.
- `fn entry_selector(self: &Self) -> u32` - This is calculated as log2 of the largest power of two less than or equal to the value of nPairs. This value indicates how many iterations of the search loop have to be made. For example, in a list of eight items, there would be three iterations of the loop.
- `fn range_shift(self: &Self) -> u32` - The value of nPairs minus the largest power of two less than or equal to nPairs. This is multiplied by the size in bytes of an entry in the table.
- `fn pairs(self: &Self) -> &'a [Subtable0Pair]` - Kerning records.
- `fn n_pairs_byte_range(self: &Self) -> Range<usize>`
- `fn search_range_byte_range(self: &Self) -> Range<usize>`
- `fn entry_selector_byte_range(self: &Self) -> Range<usize>`
- `fn range_shift_byte_range(self: &Self) -> Range<usize>`
- `fn pairs_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::kerx::Subtable0Pair

*Struct*

The type 0 `kerx` subtable kerning record.

**Fields:**
- `left: BigEndian<GlyphId16>` - The glyph index for the lefthand glyph in the kerning pair.
- `right: BigEndian<GlyphId16>` - The glyph index for the righthand glyph in the kerning pair.
- `value: BigEndian<i16>` - Kerning value.

**Methods:**

- `fn left(self: &Self) -> GlyphId16` - The glyph index for the lefthand glyph in the kerning pair.
- `fn right(self: &Self) -> GlyphId16` - The glyph index for the righthand glyph in the kerning pair.
- `fn value(self: &Self) -> i16` - Kerning value.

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



## read_fonts::tables::kerx::Subtable1

*Struct*

The type 1 `kerx` subtable.

**Generic Parameters:**
- 'a

**Fields:**
- `state_table: super::aat::ExtendedStateTable<'a, BigEndian<u16>>`
- `values: &'a [BigEndian<i16>]` - Contains the set of kerning values, one for each state.

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::kerx::Subtable2

*Struct*

The type 2 `kerx` subtable.

**Generic Parameters:**
- 'a

**Fields:**
- `data: FontData<'a>`
- `left_offset_table: super::aat::LookupU16<'a>` - Left-hand offset table.
- `right_offset_table: super::aat::LookupU16<'a>` - Right-hand offset table.
- `array: &'a [BigEndian<i16>]` - Kerning values.

**Methods:**

- `fn kerning(self: &Self, left: GlyphId, right: GlyphId) -> Option<i32>` - Returns the kerning adjustment for the given pair.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::kerx::Subtable4

*Struct*

The type 4 `kerx` subtable.

**Generic Parameters:**
- 'a

**Fields:**
- `state_table: super::aat::ExtendedStateTable<'a, BigEndian<u16>>`
- `flags: u32` - Flags for control point positioning.
- `actions: Subtable4Actions<'a>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::kerx::Subtable4Actions

*Enum*

Actions for the type 4 `kerx` subtable.

**Generic Parameters:**
- 'a

**Variants:**
- `ControlPoints(&'a [BigEndian<u16>])` - Sequence of glyph outline point indices.
- `AnchorPoints(&'a [BigEndian<u16>])` - Sequence of indices into the `ankr` table.
- `ControlPointCoords(&'a [BigEndian<i16>])` - Sequence of coordinate values.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::kerx::Subtable6

*Enum*

The type 6 `kerx` subtable.

**Generic Parameters:**
- 'a

**Variants:**
- `ShortValues(super::aat::LookupU16<'a>, super::aat::LookupU16<'a>, &'a [BigEndian<i16>], Option<&'a [BigEndian<i16>]>)`
- `LongValues(super::aat::LookupU32<'a>, super::aat::LookupU32<'a>, &'a [BigEndian<i32>], Option<&'a [BigEndian<i16>]>)`

**Methods:**

- `fn kerning(self: &Self, left: GlyphId, right: GlyphId) -> Option<i32>` - Returns the kerning adjustment for the given pair.

**Traits:** ReadArgs

**Trait Implementations:**

- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &<Self as >::Args) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::kerx::SubtableKind

*Enum*

The various `kerx` subtable formats.

**Generic Parameters:**
- 'a

**Variants:**
- `Format0(Subtable0<'a>)`
- `Format1(Subtable1<'a>)`
- `Format2(Subtable2<'a>)`
- `Format4(Subtable4<'a>)`
- `Format6(Subtable6<'a>)`

**Traits:** ReadArgs

**Trait Implementations:**

- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &<Self as >::Args) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



