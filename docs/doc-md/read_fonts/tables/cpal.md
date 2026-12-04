**read_fonts > tables > cpal**

# Module: tables::cpal

## Contents

**Structs**

- [`ColorRecord`](#colorrecord) - [CPAL (Color Record)](https://learn.microsoft.com/en-us/typography/opentype/spec/cpal#palette-entries-and-color-records) record
- [`Cpal`](#cpal) - [CPAL (Color Palette Table)](https://learn.microsoft.com/en-us/typography/opentype/spec/cpal#palette-table-header) table
- [`PaletteType`](#palettetype) - The [PaletteType](https://learn.microsoft.com/en-us/typography/opentype/spec/cpal#palette-type-array) flags.

---

## read_fonts::tables::cpal::ColorRecord

*Struct*

[CPAL (Color Record)](https://learn.microsoft.com/en-us/typography/opentype/spec/cpal#palette-entries-and-color-records) record

Contains a color in non-premultiplied BGRA form, in the sRGB color space.

**Fields:**
- `blue: u8` - Blue value (B0).
- `green: u8` - Green value (B1).
- `red: u8` - Red value (B2).
- `alpha: u8` - Alpha value (B3).

**Methods:**

- `fn blue(self: &Self) -> u8` - Blue value (B0).
- `fn green(self: &Self) -> u8` - Green value (B1).
- `fn red(self: &Self) -> u8` - Red value (B2).
- `fn alpha(self: &Self) -> u8` - Alpha value (B3).

**Traits:** Copy, Eq, Zeroable, AnyBitPattern, FixedSize

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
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



## read_fonts::tables::cpal::Cpal

*Struct*

[CPAL (Color Palette Table)](https://learn.microsoft.com/en-us/typography/opentype/spec/cpal#palette-table-header) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> u16` - Table version number (=0).
- `fn num_palette_entries(self: &Self) -> u16` - Number of palette entries in each palette.
- `fn num_palettes(self: &Self) -> u16` - Number of palettes in the table.
- `fn num_color_records(self: &Self) -> u16` - Total number of color records, combined for all palettes.
- `fn color_records_array_offset(self: &Self) -> Nullable<Offset32>` - Offset from the beginning of CPAL table to the first
- `fn color_records_array(self: &Self) -> Option<Result<&'a [ColorRecord], ReadError>>` - Attempt to resolve [`color_records_array_offset`][Self::color_records_array_offset].
- `fn color_record_indices(self: &Self) -> &'a [BigEndian<u16>]` - Index of each palette’s first color record in the combined
- `fn palette_types_array_offset(self: &Self) -> Option<Nullable<Offset32>>` - Offset from the beginning of CPAL table to the [Palette Types Array][].
- `fn palette_types_array(self: &Self) -> Option<Result<&'a [BigEndian<PaletteType>], ReadError>>` - Attempt to resolve [`palette_types_array_offset`][Self::palette_types_array_offset].
- `fn palette_labels_array_offset(self: &Self) -> Option<Nullable<Offset32>>` - Offset from the beginning of CPAL table to the [Palette Labels Array][].
- `fn palette_labels_array(self: &Self) -> Option<Result<&'a [BigEndian<NameId>], ReadError>>` - Attempt to resolve [`palette_labels_array_offset`][Self::palette_labels_array_offset].
- `fn palette_entry_labels_array_offset(self: &Self) -> Option<Nullable<Offset32>>` - Offset from the beginning of CPAL table to the [Palette Entry Labels Array][].
- `fn palette_entry_labels_array(self: &Self) -> Option<Result<&'a [BigEndian<NameId>], ReadError>>` - Attempt to resolve [`palette_entry_labels_array_offset`][Self::palette_entry_labels_array_offset].
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn num_palette_entries_byte_range(self: &Self) -> Range<usize>`
- `fn num_palettes_byte_range(self: &Self) -> Range<usize>`
- `fn num_color_records_byte_range(self: &Self) -> Range<usize>`
- `fn color_records_array_offset_byte_range(self: &Self) -> Range<usize>`
- `fn color_record_indices_byte_range(self: &Self) -> Range<usize>`
- `fn palette_types_array_offset_byte_range(self: &Self) -> Range<usize>`
- `fn palette_labels_array_offset_byte_range(self: &Self) -> Range<usize>`
- `fn palette_entry_labels_array_offset_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::cpal::PaletteType

*Struct*

The [PaletteType](https://learn.microsoft.com/en-us/typography/opentype/spec/cpal#palette-type-array) flags.

**Methods:**

- `fn empty() -> Self` - Returns an empty set of flags.
- `fn all() -> Self` - Returns the set containing all flags.
- `fn bits(self: &Self) -> u32` - Returns the raw value of the flags currently stored.
- `fn from_bits(bits: u32) -> Option<Self>` - Convert from underlying bit representation, unless that
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from underlying bit representation, dropping any bits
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
  - `fn bitor(self: Self, other: PaletteType) -> Self` - Returns the union of the two sets of flags.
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



