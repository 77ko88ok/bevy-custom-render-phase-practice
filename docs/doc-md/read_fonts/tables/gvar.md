**read_fonts > tables > gvar**

# Module: tables::gvar

## Contents

**Structs**

- [`GlyphDelta`](#glyphdelta) - Delta information for a single point or component in a glyph.
- [`GlyphVariationDataHeader`](#glyphvariationdataheader) - The [GlyphVariationData](https://learn.microsoft.com/en-us/typography/opentype/spec/gvar#the-glyphvariationdata-table-array) table
- [`Gvar`](#gvar) - The ['gvar' header](https://learn.microsoft.com/en-us/typography/opentype/spec/gvar#gvar-header)
- [`GvarFlags`](#gvarflags)
- [`SharedTuples`](#sharedtuples) - Array of tuple records shared across all glyph variation data tables.
- [`U16Or32`](#u16or32)

**Type Aliases**

- [`GlyphVariationData`](#glyphvariationdata) - Variation data specialized for the glyph variations table.

---

## read_fonts::tables::gvar::GlyphDelta

*Struct*

Delta information for a single point or component in a glyph.

**Fields:**
- `position: u16` - The point or component index.
- `x_delta: i32` - The x delta.
- `y_delta: i32` - The y delta.

**Methods:**

- `fn apply_scalar<D>(self: Self, scalar: Fixed) -> Point<D>` - Applies a tuple scalar to this delta.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **TupleDelta**
  - `fn is_point() -> bool`
  - `fn new(position: u16, x: i32, y: i32) -> Self`



## read_fonts::tables::gvar::GlyphVariationData

*Type Alias*: `super::TupleVariationData<'a, GlyphDelta>`

Variation data specialized for the glyph variations table.



## read_fonts::tables::gvar::GlyphVariationDataHeader

*Struct*

The [GlyphVariationData](https://learn.microsoft.com/en-us/typography/opentype/spec/gvar#the-glyphvariationdata-table-array) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn tuple_variation_count(self: &Self) -> TupleVariationCount` - A packed field. The high 4 bits are flags, and the low 12 bits
- `fn serialized_data_offset(self: &Self) -> Offset16` - Offset from the start of the GlyphVariationData table to the
- `fn serialized_data(self: &Self) -> Result<FontData<'a>, ReadError>` - Attempt to resolve [`serialized_data_offset`][Self::serialized_data_offset].
- `fn tuple_variation_headers(self: &Self) -> VarLenArray<'a, TupleVariationHeader<'a>>` - Array of tuple variation headers.
- `fn tuple_variation_count_byte_range(self: &Self) -> Range<usize>`
- `fn serialized_data_offset_byte_range(self: &Self) -> Range<usize>`
- `fn tuple_variation_headers_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::gvar::Gvar

*Struct*

The ['gvar' header](https://learn.microsoft.com/en-us/typography/opentype/spec/gvar#gvar-header)

**Generic Parameters:**
- 'a

**Methods:**

- `fn data_for_gid(self: &Self, gid: GlyphId) -> Result<Option<FontData<'a>>, ReadError>` - Return the raw data for this gid.
- `fn glyph_variation_data_for_range(self: &Self, offset_range: Range<usize>) -> Result<FontData<'a>, ReadError>`
- `fn as_bytes(self: &Self) -> &[u8]`
- `fn glyph_variation_data(self: &Self, gid: GlyphId) -> Result<Option<GlyphVariationData<'a>>, ReadError>` - Get the variation data for a specific glyph.
- `fn phantom_point_deltas(self: &Self, glyf: &Glyf, loca: &Loca, coords: &[F2Dot14], glyph_id: GlyphId) -> Result<Option<[Point<Fixed>; 4]>, ReadError>` - Returns the phantom point deltas for the given variation coordinates
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> MajorMinor` - Major/minor version number of the glyph variations table — set to (1,0).
- `fn axis_count(self: &Self) -> u16` - The number of variation axes for this font. This must be the
- `fn shared_tuple_count(self: &Self) -> u16` - The number of shared tuple records. Shared tuple records can be
- `fn shared_tuples_offset(self: &Self) -> Offset32` - Offset from the start of this table to the shared tuple records.
- `fn shared_tuples(self: &Self) -> Result<SharedTuples<'a>, ReadError>` - Attempt to resolve [`shared_tuples_offset`][Self::shared_tuples_offset].
- `fn glyph_count(self: &Self) -> u16` - The number of glyphs in this font. This must match the number
- `fn flags(self: &Self) -> GvarFlags` - Bit-field that gives the format of the offset array that
- `fn glyph_variation_data_array_offset(self: &Self) -> u32` - Offset from the start of this table to the array of
- `fn glyph_variation_data_offsets(self: &Self) -> ComputedArray<'a, U16Or32>` - Offsets from the start of the GlyphVariationData array to each
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn axis_count_byte_range(self: &Self) -> Range<usize>`
- `fn shared_tuple_count_byte_range(self: &Self) -> Range<usize>`
- `fn shared_tuples_offset_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_count_byte_range(self: &Self) -> Range<usize>`
- `fn flags_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_variation_data_array_offset_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_variation_data_offsets_byte_range(self: &Self) -> Range<usize>`

**Traits:** TopLevelTable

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



## read_fonts::tables::gvar::GvarFlags

*Struct*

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

**Traits:** Copy, Eq, Zeroable, AnyBitPattern

**Trait Implementations:**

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
  - `fn bitor(self: Self, other: GvarFlags) -> Self` - Returns the union of the two sets of flags.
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



## read_fonts::tables::gvar::SharedTuples

*Struct*

Array of tuple records shared across all glyph variation data tables.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn tuples(self: &Self) -> ComputedArray<'a, Tuple<'a>>`
- `fn tuples_byte_range(self: &Self) -> Range<usize>`
- `fn read(data: FontData<'a>, shared_tuple_count: u16, axis_count: u16) -> Result<Self, ReadError>` - A constructor that requires additional arguments.

**Traits:** ReadArgs

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &(u16, u16)) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::gvar::U16Or32

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn get(self: Self) -> u32`

**Traits:** ReadArgs, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ComputeSize**
  - `fn compute_size(args: &GvarFlags) -> Result<usize, ReadError>`
- **FontReadWithArgs**
  - `fn read_with_args(data: FontData, args: &<Self as >::Args) -> Result<Self, ReadError>`



