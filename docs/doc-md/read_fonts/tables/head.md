**read_fonts > tables > head**

# Module: tables::head

## Contents

**Structs**

- [`Flags`](#flags) - The `flags` field for the head table.
- [`Head`](#head) - The [head](https://docs.microsoft.com/en-us/typography/opentype/spec/head)
- [`MacStyle`](#macstyle) - The `macStyle` field for the head table.

---

## read_fonts::tables::head::Flags

*Struct*

The `flags` field for the head table.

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
  - `fn bitor(self: Self, other: Flags) -> Self` - Returns the union of the two sets of flags.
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



## read_fonts::tables::head::Head

*Struct*

The [head](https://docs.microsoft.com/en-us/typography/opentype/spec/head)
(font header) table.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> MajorMinor` - Version number of the font header table, set to (1, 0)
- `fn font_revision(self: &Self) -> Fixed` - Set by font manufacturer.
- `fn checksum_adjustment(self: &Self) -> u32` - To compute: set it to 0, sum the entire font as uint32, then
- `fn magic_number(self: &Self) -> u32` - Set to 0x5F0F3CF5.
- `fn flags(self: &Self) -> Flags` - See the flags enum.
- `fn units_per_em(self: &Self) -> u16` - Set to a value from 16 to 16384. Any value in this range is
- `fn created(self: &Self) -> LongDateTime` - Number of seconds since 12:00 midnight that started January 1st
- `fn modified(self: &Self) -> LongDateTime` - Number of seconds since 12:00 midnight that started January 1st
- `fn x_min(self: &Self) -> i16` - Minimum x coordinate across all glyph bounding boxes.
- `fn y_min(self: &Self) -> i16` - Minimum y coordinate across all glyph bounding boxes.
- `fn x_max(self: &Self) -> i16` - Maximum x coordinate across all glyph bounding boxes.
- `fn y_max(self: &Self) -> i16` - Maximum y coordinate across all glyph bounding boxes.
- `fn mac_style(self: &Self) -> MacStyle` - Bits identifying the font's style; see [MacStyle]
- `fn lowest_rec_ppem(self: &Self) -> u16` - Smallest readable size in pixels.
- `fn font_direction_hint(self: &Self) -> i16` - Deprecated (Set to 2).
- `fn index_to_loc_format(self: &Self) -> i16` - 0 for short offsets (Offset16), 1 for long (Offset32).
- `fn glyph_data_format(self: &Self) -> i16` - 0 for current format.
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn font_revision_byte_range(self: &Self) -> Range<usize>`
- `fn checksum_adjustment_byte_range(self: &Self) -> Range<usize>`
- `fn magic_number_byte_range(self: &Self) -> Range<usize>`
- `fn flags_byte_range(self: &Self) -> Range<usize>`
- `fn units_per_em_byte_range(self: &Self) -> Range<usize>`
- `fn created_byte_range(self: &Self) -> Range<usize>`
- `fn modified_byte_range(self: &Self) -> Range<usize>`
- `fn x_min_byte_range(self: &Self) -> Range<usize>`
- `fn y_min_byte_range(self: &Self) -> Range<usize>`
- `fn x_max_byte_range(self: &Self) -> Range<usize>`
- `fn y_max_byte_range(self: &Self) -> Range<usize>`
- `fn mac_style_byte_range(self: &Self) -> Range<usize>`
- `fn lowest_rec_ppem_byte_range(self: &Self) -> Range<usize>`
- `fn font_direction_hint_byte_range(self: &Self) -> Range<usize>`
- `fn index_to_loc_format_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_data_format_byte_range(self: &Self) -> Range<usize>`

**Traits:** TopLevelTable

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::head::MacStyle

*Struct*

The `macStyle` field for the head table.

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
  - `fn bitor(self: Self, other: MacStyle) -> Self` - Returns the union of the two sets of flags.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - Disables all flags disabled in the set.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - Returns the set difference of the two sets of flags.
- **Binary**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



