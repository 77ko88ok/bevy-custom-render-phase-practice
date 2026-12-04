**ktx2 > enums**

# Module: enums

## Contents

**Structs**

- [`ColorModel`](#colormodel) - Color model from the Khronos Data Format specification.
- [`ColorPrimaries`](#colorprimaries) - Color primaries from the Khronos Data Format specification.
- [`Format`](#format) - Vulkan `VkFormat` values for the texture's texel format.
- [`SupercompressionScheme`](#supercompressionscheme) - Supercompression applied to mip level data.
- [`TransferFunction`](#transferfunction) - Transfer function (OETF/EOTF) from the Khronos Data Format specification.

---

## ktx2::enums::ColorModel

*Struct*

Color model from the Khronos Data Format specification.

`None` (raw value `0`) means unspecified. Values 128+ are
compressed-format models (BC, ETC, ASTC, etc.).

**Tuple Struct**: `()`

**Methods:**

- `fn new(x: u8) -> Option<Self>`
- `fn value(self: &Self) -> u8`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## ktx2::enums::ColorPrimaries

*Struct*

Color primaries from the Khronos Data Format specification.

`None` (raw value `0`) means unspecified. [`BT709`](Self::BT709) is
the most common value (sRGB / Rec. 709).

**Tuple Struct**: `()`

**Methods:**

- `fn new(x: u8) -> Option<Self>`
- `fn value(self: &Self) -> u8`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## ktx2::enums::Format

*Struct*

Vulkan `VkFormat` values for the texture's texel format.

Wraps a non-zero `u32`. A value of `0` (`VK_FORMAT_UNDEFINED`) is
represented as `None` at the [`Header`](crate::Header) level, used
for Basis Universal and other supercompressed universal formats
where the actual GPU format is chosen at transcode time.

Unknown non-zero format values are preserved — use [`value()`](Self::value)
to get the raw `u32` for passing to Vulkan.

Intentionally omitted formats:
- (scaled) *_USCALED/*_SSCALED: prohibited by KTX2. They are intended
  for vertex data, almost no implementations support them for texturing,
  and the DFD cannot distinguish them from int values.
- (multiplanar) *_[2-9]PLANE_*: prohibited by KTX2. Multiplanar formats
  are not supported.
- (tensors) VK_ARM_tensors: basic DFDs cannot represent tensor formats,
  so while not explicitly prohibited, these are omitted.

NOTE: If variants are added or removed, update the match in
`dfd/generate.rs` as well.

**Tuple Struct**: `()`

**Methods:**

- `fn new(x: u32) -> Option<Self>`
- `fn value(self: &Self) -> u32`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## ktx2::enums::SupercompressionScheme

*Struct*

Supercompression applied to mip level data.

`None` (raw value `0`) at the [`Header`](crate::Header) level means
no supercompression — level data is ready to use directly.

Vendor-specific schemes use IDs `>= 0x10000`.

**Tuple Struct**: `()`

**Methods:**

- `fn new(x: u32) -> Option<Self>`
- `fn value(self: &Self) -> u32`

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## ktx2::enums::TransferFunction

*Struct*

Transfer function (OETF/EOTF) from the Khronos Data Format specification.

`None` (raw value `0`) means unspecified. [`SRGB`](Self::SRGB) and
[`Linear`](Self::Linear) are the most common values for game textures.

**Tuple Struct**: `()`

**Methods:**

- `fn new(x: u8) -> Option<Self>`
- `fn value(self: &Self) -> u8`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



