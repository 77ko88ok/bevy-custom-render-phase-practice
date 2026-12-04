**ktx2 > dfd**

# Module: dfd

## Contents

**Structs**

- [`Basic`](#basic) - "Basic" DFD block, containing information about texture-like data.
- [`BlockHeader`](#blockheader) - DFD block header, containing what type and version of block.
- [`ChannelTypeQualifiers`](#channeltypequalifiers) - Qualifiers modifying the channel type of a [`SampleInformation`] entry.
- [`DataFormatFlags`](#dataformatflags) - Flags modifying the interpretation of color data in a [`Basic`] block.
- [`SampleInformation`](#sampleinformation) - Information about each "sample" within an image.

**Enums**

- [`Block`](#block) - DFD block, containing a header and a data blob.

---

## ktx2::dfd::Basic

*Struct*

"Basic" DFD block, containing information about texture-like data.

This is the most common type of DFD block found in KTX2 files.

**Fields:**
- `color_model: Option<crate::ColorModel>` - The set of color (or other data) channels which may be encoded within the data,
- `color_primaries: Option<crate::ColorPrimaries>` - The color primaries used by the data.
- `transfer_function: Option<crate::TransferFunction>` - The function converting the encoded data to a linear color space.
- `flags: DataFormatFlags` - Boolean flags modifying properties of the data. In practice,
- `texel_block_dimensions: [core::num::NonZeroU8; 4]` - The dimensions of each "block" of texels in the image. For uncompressed formats, this is always 1x1x1x1.
- `bytes_planes: [u8; 8]` - The number of bytes in each plane of the data.
- `sample_information: alloc::vec::Vec<SampleInformation>` - Information about each "sample" within the data, describing how to interpret their bits of the data as color or other information.

**Methods:**

- `fn from_format(format: crate::Format) -> Result<(Self, u32), BuildError>` - Creates a [`Basic`] DFD block for the given [`Format`](crate::Format),
- `fn from_format_with(format: crate::Format, alpha_premultiplied: bool, transfer_function: Option<TransferFunction>, color_primaries: Option<ColorPrimaries>, color_model: Option<ColorModel>) -> Result<(Self, u32), BuildError>` - Creates a [`Basic`] DFD block for the given [`Format`](crate::Format),
- `fn parse(bytes: &[u8]) -> Result<Self, ParseError>` - Parses a [`Basic`] block from the start of `bytes`.
- `fn serialized_length(self: &Self) -> usize` - Number of bytes the serialized form of this block will take up.
- `fn to_bytes(self: &Self, output: & mut [u8])` - Serializes this block to a given slice of bytes. The slice must be at least [`serialized_length`](Self::serialized_length) bytes long.
- `fn to_vec(self: &Self) -> Vec<u8>` - Serializes this block to a vector of bytes.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## ktx2::dfd::Block

*Enum*

DFD block, containing a header and a data blob.

The header describes the type of block, and the data blob contains the block's contents.

**Variants:**
- `Basic(Basic)` - "Basic" DFD block. This is what most KTX2 files contain.
- `Unknown{ header: BlockHeader, data: alloc::vec::Vec<u8> }` - DFD block type unknown to the ktx2 crate. Use the header

**Methods:**

- `fn serialized_length(self: &Self) -> usize` - Number of bytes the serialized form of this block will take up,
- `fn to_bytes(self: &Self, output: & mut [u8])` - Serializes this block to a given slice of bytes. The slice must be at least
- `fn to_vec(self: &Self) -> Vec<u8>` - Serializes this block to a vector of bytes.

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## ktx2::dfd::BlockHeader

*Struct*

DFD block header, containing what type and version of block.

Implementations can skip blocks with unrecognized headers, allowing unknown data to be ignored.

**Fields:**
- `vendor_id: u32` - 17-bit organization identifier. `0` is Khronos. PCI SIG IDs use bits 0–15 with bit 16
- `descriptor_type: u32` - 15-bit vendor-defined identifier distinguishing between data representations.
- `version_number: u16` - Vendor-defined version, intended for backwards-compatible updates to a descriptor block.

**Methods:**

- `fn as_bytes(self: &Self, descriptor_block_size: u16) -> [u8; 8]` - Serializes the block header to bytes. `descriptor_block_size` is the

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## ktx2::dfd::ChannelTypeQualifiers

*Struct*

Qualifiers modifying the channel type of a [`SampleInformation`] entry.

Multiple samples with the same channel and position are combined into a single logical
("virtual") sample. Samples without [`EXPONENT`](Self::EXPONENT) set contribute to the
**base value** — the primary numeric content of the channel (e.g. a color intensity or
mantissa). Samples with [`EXPONENT`](Self::EXPONENT) set act as **modifiers** that
transform the base value — the interpretation depends on the combination of flags:

| `EXPONENT` | `LINEAR` | `FLOAT` | Interpretation |
|:----------:|:--------:|:-------:|----------------|
| - | - | - | Base value, modified by [`TransferFunction`] |
| - | L | - | Base value, always linear (ignores [`TransferFunction`]) |
| - | - | F | Base value is a standard float (10/11/16/32/64-bit) |
| E | - | - | Exponent: `base × 2^modifier` |
| E | - | F | Multiplier: `base × modifier` |
| E | L | - | Divisor: `base / modifier` |
| E | L | F | Power: `base ^ modifier` |

For a long and more confusing explanation of this, see the [DFD specification][dfd-spec].

[dfd-spec]: https://registry.khronos.org/DataFormat/specs/1.4/dataformat.1.4.inline.html#_sample_emphasis_role_strong_emphasis_channeltype_emphasis_emphasis_emphasis_role_strong_emphasis_channelid_emphasis_emphasis_and_qualifiers

**Tuple Struct**: `()`

**Methods:**

- `fn iter(self: &Self) -> $crate::iter::Iter<ChannelTypeQualifiers>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<ChannelTypeQualifiers>` - Yield a set of contained named flags values.
- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u8` - Get the underlying bits value.
- `fn from_bits(bits: u8) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u8) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u8) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.

**Traits:** Eq, Copy, PublicFlags

**Trait Implementations:**

- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Flags**
  - `fn bits(self: &Self) -> u8`
  - `fn from_bits_retain(bits: u8) -> ChannelTypeQualifiers`
  - `fn all_named() -> ChannelTypeQualifiers`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **BitOr**
  - `fn bitor(self: Self, other: ChannelTypeQualifiers) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.



## ktx2::dfd::DataFormatFlags

*Struct*

Flags modifying the interpretation of color data in a [`Basic`] block.

Controls whether color values have been pre-scaled by the alpha channel. Has no effect
if the format does not contain an alpha channel.

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u8` - Get the underlying bits value.
- `fn from_bits(bits: u8) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u8) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u8) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<DataFormatFlags>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<DataFormatFlags>` - Yield a set of contained named flags values.

**Traits:** Eq, Copy, PublicFlags

**Trait Implementations:**

- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Flags**
  - `fn bits(self: &Self) -> u8`
  - `fn from_bits_retain(bits: u8) -> DataFormatFlags`
  - `fn all_named() -> DataFormatFlags`
- **BitOr**
  - `fn bitor(self: Self, other: DataFormatFlags) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Default**
  - `fn default() -> Self`
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`



## ktx2::dfd::SampleInformation

*Struct*

Information about each "sample" within an image.

A "sample" consisting of a single channel of data and with a
single corresponding "position" within the texel block.

See the [DFD specification][dfd-spec] for more extremely verbose information.

[dfd-spec]: https://registry.khronos.org/DataFormat/specs/1.4/dataformat.1.4.inline.html#_anchor_id_sample_xreflabel_sample_sample_information

**Fields:**
- `bit_offset: u16` - Offset from the beginning of the texel block in bits.
- `bit_length: core::num::NonZeroU8` - The length of this sample in bits.
- `channel_type: u8` - The type of channel this sample represents. This varies by [`ColorModel`].
- `channel_type_qualifiers: ChannelTypeQualifiers` - Qualifiers modifying the channel type.
- `sample_positions: [u8; 4]` - The position in texels of this sample relative to the 0,0,0,0 texel in the 4D texel block.
- `lower: u32` - The sample value that maps to the format's logical minimum — typically `0` for unsigned
- `upper: u32` - The sample value that maps to `1.0` (the white point), or `0.5` for chroma channels in

**Methods:**

- `fn as_bytes(self: &Self) -> [u8; 16]` - Serializes this sample information to bytes.
- `fn from_bytes(bytes: &[u8; 16]) -> Result<Self, ParseError>` - Deserializes sample information from the given bytes.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



