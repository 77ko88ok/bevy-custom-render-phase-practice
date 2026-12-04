**read_fonts > tables > sbix**

# Module: tables::sbix

## Contents

**Structs**

- [`GlyphData`](#glyphdata) - [Glyph data](https://learn.microsoft.com/en-us/typography/opentype/spec/sbix#glyph-data) table
- [`HeaderFlags`](#headerflags) - Sbix header flags.
- [`Sbix`](#sbix) - The [sbix (Standard Bitmap Graphics)](https://docs.microsoft.com/en-us/typography/opentype/spec/sbix) table
- [`Strike`](#strike) - [Strike](https://learn.microsoft.com/en-us/typography/opentype/spec/sbix#strikes) header table

---

## read_fonts::tables::sbix::GlyphData

*Struct*

[Glyph data](https://learn.microsoft.com/en-us/typography/opentype/spec/sbix#glyph-data) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn origin_offset_x(self: &Self) -> i16` - The horizontal (x-axis) position of the left edge of the bitmap graphic in relation to the glyph design space origin.
- `fn origin_offset_y(self: &Self) -> i16` - The vertical (y-axis) position of the bottom edge of the bitmap graphic in relation to the glyph design space origin.
- `fn graphic_type(self: &Self) -> Tag` - Indicates the format of the embedded graphic data: one of 'jpg ', 'png ' or 'tiff', or the special format 'dupe'.
- `fn data(self: &Self) -> &'a [u8]` - The actual embedded graphic data. The total length is inferred from sequential entries in the glyphDataOffsets array and the fixed size (8 bytes) of the preceding fields.
- `fn origin_offset_x_byte_range(self: &Self) -> Range<usize>`
- `fn origin_offset_y_byte_range(self: &Self) -> Range<usize>`
- `fn graphic_type_byte_range(self: &Self) -> Range<usize>`
- `fn data_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::sbix::HeaderFlags

*Struct*

Sbix header flags.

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
  - `fn bitor(self: Self, other: HeaderFlags) -> Self` - Returns the union of the two sets of flags.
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



## read_fonts::tables::sbix::Sbix

*Struct*

The [sbix (Standard Bitmap Graphics)](https://docs.microsoft.com/en-us/typography/opentype/spec/sbix) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn read(data: FontData<'a>, num_glyphs: u16) -> Result<Self, ReadError>` - A constructor that requires additional arguments.
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> u16` - Table version number — set to 1.
- `fn flags(self: &Self) -> HeaderFlags` - Bit 0: Set to 1.
- `fn num_strikes(self: &Self) -> u32` - Number of bitmap strikes.
- `fn strike_offsets(self: &Self) -> &'a [BigEndian<Offset32>]` - Offsets from the beginning of the 'sbix' table to data for each individual bitmap strike.
- `fn strikes(self: &Self) -> ArrayOfOffsets<'a, Strike<'a>, Offset32>` - A dynamically resolving wrapper for [`strike_offsets`][Self::strike_offsets].
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn flags_byte_range(self: &Self) -> Range<usize>`
- `fn num_strikes_byte_range(self: &Self) -> Range<usize>`
- `fn strike_offsets_byte_range(self: &Self) -> Range<usize>`

**Traits:** ReadArgs, TopLevelTable

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &u16) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::sbix::Strike

*Struct*

[Strike](https://learn.microsoft.com/en-us/typography/opentype/spec/sbix#strikes) header table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn ppem(self: &Self) -> u16` - The PPEM size for which this strike was designed.
- `fn ppi(self: &Self) -> u16` - The device pixel density (in PPI) for which this strike was designed. (E.g., 96 PPI, 192 PPI.)
- `fn glyph_data_offsets(self: &Self) -> &'a [BigEndian<u32>]` - Offset from the beginning of the strike data header to bitmap data for an individual glyph ID.
- `fn ppem_byte_range(self: &Self) -> Range<usize>`
- `fn ppi_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_data_offsets_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_data(self: &Self, glyph_id: GlyphId) -> Result<Option<GlyphData<'a>>, ReadError>`
- `fn read(data: FontData<'a>, num_glyphs: u16) -> Result<Self, ReadError>` - A constructor that requires additional arguments.

**Traits:** ReadArgs

**Trait Implementations:**

- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &u16) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



