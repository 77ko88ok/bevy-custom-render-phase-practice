**wgpu_types > texture > format**

# Module: texture::format

## Contents

**Structs**

- [`TextureChannel`](#texturechannel) - Represents the different format channels of a texture format.
- [`TextureFormatFeatureFlags`](#textureformatfeatureflags) - Feature flags for a texture format.
- [`TextureFormatFeatures`](#textureformatfeatures) - Features supported by a given texture format

**Enums**

- [`AstcBlock`](#astcblock) - ASTC block dimensions
- [`AstcChannel`](#astcchannel) - ASTC RGBA channel
- [`TextureFormat`](#textureformat) - Format in which a texture’s texels are stored in GPU memory.

---

## wgpu_types::texture::format::AstcBlock

*Enum*

ASTC block dimensions

**Variants:**
- `B4x4` - 4x4 block compressed texture. 16 bytes per block (8 bit/px).
- `B5x4` - 5x4 block compressed texture. 16 bytes per block (6.4 bit/px).
- `B5x5` - 5x5 block compressed texture. 16 bytes per block (5.12 bit/px).
- `B6x5` - 6x5 block compressed texture. 16 bytes per block (4.27 bit/px).
- `B6x6` - 6x6 block compressed texture. 16 bytes per block (3.56 bit/px).
- `B8x5` - 8x5 block compressed texture. 16 bytes per block (3.2 bit/px).
- `B8x6` - 8x6 block compressed texture. 16 bytes per block (2.67 bit/px).
- `B8x8` - 8x8 block compressed texture. 16 bytes per block (2 bit/px).
- `B10x5` - 10x5 block compressed texture. 16 bytes per block (2.56 bit/px).
- `B10x6` - 10x6 block compressed texture. 16 bytes per block (2.13 bit/px).
- `B10x8` - 10x8 block compressed texture. 16 bytes per block (1.6 bit/px).
- `B10x10` - 10x10 block compressed texture. 16 bytes per block (1.28 bit/px).
- `B12x10` - 12x10 block compressed texture. 16 bytes per block (1.07 bit/px).
- `B12x12` - 12x12 block compressed texture. 16 bytes per block (0.89 bit/px).

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## wgpu_types::texture::format::AstcChannel

*Enum*

ASTC RGBA channel

**Variants:**
- `Unorm` - 8 bit integer RGBA, [0, 255] converted to/from linear-color float [0, 1] in shader.
- `UnormSrgb` - 8 bit integer RGBA, Srgb-color [0, 255] converted to/from linear-color float [0, 1] in shader.
- `Hdr` - floating-point RGBA, linear-color float can be outside of the [0, 1] range.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_types::texture::format::TextureChannel

*Struct*

Represents the different format channels of a texture format.

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u16` - Get the underlying bits value.
- `fn from_bits(bits: u16) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u16) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u16) -> Self` - Convert from a bits value exactly.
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
- `fn iter(self: &Self) -> $crate::iter::Iter<TextureChannel>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<TextureChannel>` - Yield a set of contained named flags values.

**Traits:** Copy, PublicFlags, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u16`
  - `fn from_bits_retain(bits: u16) -> TextureChannel`
  - `fn all_named() -> TextureChannel`
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: TextureChannel) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.



## wgpu_types::texture::format::TextureFormat

*Enum*

Format in which a texture’s texels are stored in GPU memory.

Certain formats additionally specify a conversion.
When these formats are used in a shader, the conversion automatically takes place when loading
from or storing to the texture.

* `Unorm` formats linearly scale the integer range of the storage format to a floating-point
  range of 0 to 1, inclusive.
* `Snorm` formats linearly scale the integer range of the storage format to a floating-point
  range of &minus;1 to 1, inclusive, except that the most negative value
  (&minus;128 for 8-bit, &minus;32768 for 16-bit) is excluded; on conversion,
  it is treated as identical to the second most negative
  (&minus;127 for 8-bit, &minus;32767 for 16-bit),
  so that the positive and negative ranges are symmetric.
* `UnormSrgb` formats apply the [sRGB transfer function] so that the storage is sRGB encoded
  while the shader works with linear intensity values.
* `Uint`, `Sint`, and `Float` formats perform no conversion.

Corresponds to [WebGPU `GPUTextureFormat`](
https://gpuweb.github.io/gpuweb/#enumdef-gputextureformat).

[sRGB transfer function]: https://en.wikipedia.org/wiki/SRGB#Transfer_function_(%22gamma%22)

**Variants:**
- `R8Unorm` - Red channel only. 8 bit integer per channel. [0, 255] converted to/from float [0, 1] in shader.
- `R8Snorm` - Red channel only. 8 bit integer per channel. [&minus;127, 127] converted to/from float [&minus;1, 1] in shader.
- `R8Uint` - Red channel only. 8 bit integer per channel. Unsigned in shader.
- `R8Sint` - Red channel only. 8 bit integer per channel. Signed in shader.
- `R16Uint` - Red channel only. 16 bit integer per channel. Unsigned in shader.
- `R16Sint` - Red channel only. 16 bit integer per channel. Signed in shader.
- `R16Unorm` - Red channel only. 16 bit integer per channel. [0, 65535] converted to/from float [0, 1] in shader.
- `R16Snorm` - Red channel only. 16 bit integer per channel. [&minus;32767, 32767] converted to/from float [&minus;1, 1] in shader.
- `R16Float` - Red channel only. 16 bit float per channel. Float in shader.
- `Rg8Unorm` - Red and green channels. 8 bit integer per channel. [0, 255] converted to/from float [0, 1] in shader.
- `Rg8Snorm` - Red and green channels. 8 bit integer per channel. [&minus;127, 127] converted to/from float [&minus;1, 1] in shader.
- `Rg8Uint` - Red and green channels. 8 bit integer per channel. Unsigned in shader.
- `Rg8Sint` - Red and green channels. 8 bit integer per channel. Signed in shader.
- `R32Uint` - Red channel only. 32 bit integer per channel. Unsigned in shader.
- `R32Sint` - Red channel only. 32 bit integer per channel. Signed in shader.
- `R32Float` - Red channel only. 32 bit float per channel. Float in shader.
- `Rg16Uint` - Red and green channels. 16 bit integer per channel. Unsigned in shader.
- `Rg16Sint` - Red and green channels. 16 bit integer per channel. Signed in shader.
- `Rg16Unorm` - Red and green channels. 16 bit integer per channel. [0, 65535] converted to/from float [0, 1] in shader.
- `Rg16Snorm` - Red and green channels. 16 bit integer per channel. [&minus;32767, 32767] converted to/from float [&minus;1, 1] in shader.
- `Rg16Float` - Red and green channels. 16 bit float per channel. Float in shader.
- `Rgba8Unorm` - Red, green, blue, and alpha channels. 8 bit integer per channel. [0, 255] converted to/from float [0, 1] in shader.
- `Rgba8UnormSrgb` - Red, green, blue, and alpha channels. 8 bit integer per channel. Srgb-color [0, 255] converted to/from linear-color float [0, 1] in shader.
- `Rgba8Snorm` - Red, green, blue, and alpha channels. 8 bit integer per channel. [&minus;127, 127] converted to/from float [&minus;1, 1] in shader.
- `Rgba8Uint` - Red, green, blue, and alpha channels. 8 bit integer per channel. Unsigned in shader.
- `Rgba8Sint` - Red, green, blue, and alpha channels. 8 bit integer per channel. Signed in shader.
- `Bgra8Unorm` - Blue, green, red, and alpha channels. 8 bit integer per channel. [0, 255] converted to/from float [0, 1] in shader.
- `Bgra8UnormSrgb` - Blue, green, red, and alpha channels. 8 bit integer per channel. Srgb-color [0, 255] converted to/from linear-color float [0, 1] in shader.
- `Rgb9e5Ufloat` - Packed unsigned float with 9 bits mantisa for each RGB component, then a common 5 bits exponent
- `Rgb10a2Uint` - Red, green, blue, and alpha channels. 10 bit integer for RGB channels, 2 bit integer for alpha channel. Unsigned in shader.
- `Rgb10a2Unorm` - Red, green, blue, and alpha channels. 10 bit integer for RGB channels, 2 bit integer for alpha channel. [0, 1023] ([0, 3] for alpha) converted to/from float [0, 1] in shader.
- `Rg11b10Ufloat` - Red, green, and blue channels. 11 bit float with no sign bit for RG channels. 10 bit float with no sign bit for blue channel. Float in shader.
- `R64Uint` - Red channel only. 64 bit integer per channel. Unsigned in shader.
- `Rg32Uint` - Red and green channels. 32 bit integer per channel. Unsigned in shader.
- `Rg32Sint` - Red and green channels. 32 bit integer per channel. Signed in shader.
- `Rg32Float` - Red and green channels. 32 bit float per channel. Float in shader.
- `Rgba16Uint` - Red, green, blue, and alpha channels. 16 bit integer per channel. Unsigned in shader.
- `Rgba16Sint` - Red, green, blue, and alpha channels. 16 bit integer per channel. Signed in shader.
- `Rgba16Unorm` - Red, green, blue, and alpha channels. 16 bit integer per channel. [0, 65535] converted to/from float [0, 1] in shader.
- `Rgba16Snorm` - Red, green, blue, and alpha. 16 bit integer per channel. [&minus;32767, 32767] converted to/from float [&minus;1, 1] in shader.
- `Rgba16Float` - Red, green, blue, and alpha channels. 16 bit float per channel. Float in shader.
- `Rgba32Uint` - Red, green, blue, and alpha channels. 32 bit integer per channel. Unsigned in shader.
- `Rgba32Sint` - Red, green, blue, and alpha channels. 32 bit integer per channel. Signed in shader.
- `Rgba32Float` - Red, green, blue, and alpha channels. 32 bit float per channel. Float in shader.
- `Stencil8` - Stencil format with 8 bit integer stencil.
- `Depth16Unorm` - Special depth format with 16 bit integer depth.
- `Depth24Plus` - Special depth format with at least 24 bit integer depth.
- `Depth24PlusStencil8` - Special depth/stencil format with at least 24 bit integer depth and 8 bits integer stencil.
- `Depth32Float` - Special depth format with 32 bit floating point depth.
- `Depth32FloatStencil8` - Special depth/stencil format with 32 bit floating point depth and 8 bits integer stencil.
- `NV12` - YUV 4:2:0 chroma subsampled format.
- `P010` - YUV 4:2:0 chroma subsampled format.
- `Bc1RgbaUnorm` - 4x4 block compressed texture. 8 bytes per block (4 bit/px). 4 color + alpha pallet. 5 bit R + 6 bit G + 5 bit B + 1 bit alpha.
- `Bc1RgbaUnormSrgb` - 4x4 block compressed texture. 8 bytes per block (4 bit/px). 4 color + alpha pallet. 5 bit R + 6 bit G + 5 bit B + 1 bit alpha.
- `Bc2RgbaUnorm` - 4x4 block compressed texture. 16 bytes per block (8 bit/px). 4 color pallet. 5 bit R + 6 bit G + 5 bit B + 4 bit alpha.
- `Bc2RgbaUnormSrgb` - 4x4 block compressed texture. 16 bytes per block (8 bit/px). 4 color pallet. 5 bit R + 6 bit G + 5 bit B + 4 bit alpha.
- `Bc3RgbaUnorm` - 4x4 block compressed texture. 16 bytes per block (8 bit/px). 4 color pallet + 8 alpha pallet. 5 bit R + 6 bit G + 5 bit B + 8 bit alpha.
- `Bc3RgbaUnormSrgb` - 4x4 block compressed texture. 16 bytes per block (8 bit/px). 4 color pallet + 8 alpha pallet. 5 bit R + 6 bit G + 5 bit B + 8 bit alpha.
- `Bc4RUnorm` - 4x4 block compressed texture. 8 bytes per block (4 bit/px). 8 color pallet. 8 bit R.
- `Bc4RSnorm` - 4x4 block compressed texture. 8 bytes per block (4 bit/px). 8 color pallet. 8 bit R.
- `Bc5RgUnorm` - 4x4 block compressed texture. 16 bytes per block (8 bit/px). 8 color red pallet + 8 color green pallet. 8 bit RG.
- `Bc5RgSnorm` - 4x4 block compressed texture. 16 bytes per block (8 bit/px). 8 color red pallet + 8 color green pallet. 8 bit RG.
- `Bc6hRgbUfloat` - 4x4 block compressed texture. 16 bytes per block (8 bit/px). Variable sized pallet. 16 bit unsigned float RGB. Float in shader.
- `Bc6hRgbFloat` - 4x4 block compressed texture. 16 bytes per block (8 bit/px). Variable sized pallet. 16 bit signed float RGB. Float in shader.
- `Bc7RgbaUnorm` - 4x4 block compressed texture. 16 bytes per block (8 bit/px). Variable sized pallet. 8 bit integer RGBA.
- `Bc7RgbaUnormSrgb` - 4x4 block compressed texture. 16 bytes per block (8 bit/px). Variable sized pallet. 8 bit integer RGBA.
- `Etc2Rgb8Unorm` - 4x4 block compressed texture. 8 bytes per block (4 bit/px). Complex pallet. 8 bit integer RGB.
- `Etc2Rgb8UnormSrgb` - 4x4 block compressed texture. 8 bytes per block (4 bit/px). Complex pallet. 8 bit integer RGB.
- `Etc2Rgb8A1Unorm` - 4x4 block compressed texture. 8 bytes per block (4 bit/px). Complex pallet. 8 bit integer RGB + 1 bit alpha.
- `Etc2Rgb8A1UnormSrgb` - 4x4 block compressed texture. 8 bytes per block (4 bit/px). Complex pallet. 8 bit integer RGB + 1 bit alpha.
- `Etc2Rgba8Unorm` - 4x4 block compressed texture. 16 bytes per block (8 bit/px). Complex pallet. 8 bit integer RGB + 8 bit alpha.
- `Etc2Rgba8UnormSrgb` - 4x4 block compressed texture. 16 bytes per block (8 bit/px). Complex pallet. 8 bit integer RGB + 8 bit alpha.
- `EacR11Unorm` - 4x4 block compressed texture. 8 bytes per block (4 bit/px). Complex pallet. 11 bit integer R.
- `EacR11Snorm` - 4x4 block compressed texture. 8 bytes per block (4 bit/px). Complex pallet. 11 bit integer R.
- `EacRg11Unorm` - 4x4 block compressed texture. 16 bytes per block (8 bit/px). Complex pallet. 11 bit integer R + 11 bit integer G.
- `EacRg11Snorm` - 4x4 block compressed texture. 16 bytes per block (8 bit/px). Complex pallet. 11 bit integer R + 11 bit integer G.
- `Astc{ block: AstcBlock, channel: AstcChannel }` - block compressed texture. 16 bytes per block.

**Methods:**

- `fn aspect_specific_format(self: &Self, aspect: TextureAspect) -> Option<Self>` - Returns the aspect-specific format of the original format
- `fn is_depth_stencil_component(self: &Self, combined_format: Self) -> bool` - Returns `true` if `self` is a depth or stencil component of the given
- `fn is_depth_stencil_format(self: &Self) -> bool` - Returns `true` if the format is a depth and/or stencil format
- `fn is_combined_depth_stencil_format(self: &Self) -> bool` - Returns `true` if the format is a combined depth-stencil format
- `fn is_multi_planar_format(self: &Self) -> bool` - Returns `true` if the format is a multi-planar format
- `fn planes(self: &Self) -> Option<u32>` - Returns the number of planes a multi-planar format has.
- `fn subsampling_factors(self: &Self, plane: Option<u32>) -> (u32, u32)` - Returns the subsampling factor for the indicated plane of a multi-planar format.
- `fn channels(self: &Self) -> TextureChannel` - Returns a [TextureChannel] with the bits set where the texture format contains
- `fn has_color_aspect(self: &Self) -> bool` - Returns `true` if the format has a color aspect
- `fn has_depth_aspect(self: &Self) -> bool` - Returns `true` if the format has a depth aspect
- `fn has_stencil_aspect(self: &Self) -> bool` - Returns `true` if the format has a stencil aspect
- `fn size_multiple_requirement(self: &Self) -> (u32, u32)` - Returns the size multiple requirement for a texture using this format.
- `fn block_dimensions(self: &Self) -> (u32, u32)` - Returns the dimension of a [block](https://gpuweb.github.io/gpuweb/#texel-block) of texels.
- `fn is_compressed(self: &Self) -> bool` - Returns `true` for compressed formats.
- `fn is_bcn(self: &Self) -> bool` - Returns `true` for BCn compressed formats.
- `fn is_astc(self: &Self) -> bool` - Returns `true` for ASTC compressed formats.
- `fn required_features(self: &Self) -> Features` - Returns the required features (if any) in order to use the texture.
- `fn guaranteed_format_features(self: &Self, device_features: Features) -> TextureFormatFeatures` - Returns the format features guaranteed by the WebGPU spec.
- `fn sample_type(self: &Self, aspect: Option<TextureAspect>, device_features: Option<Features>) -> Option<TextureSampleType>` - Returns the sample type compatible with this format and aspect.
- `fn block_size(self: &Self, aspect: Option<TextureAspect>) -> Option<u32>` - The number of bytes one [texel block](https://gpuweb.github.io/gpuweb/#texel-block) occupies during an image copy, if applicable.
- `fn block_copy_size(self: &Self, aspect: Option<TextureAspect>) -> Option<u32>` - The number of bytes one [texel block](https://gpuweb.github.io/gpuweb/#texel-block) occupies during an image copy, if applicable.
- `fn target_pixel_byte_cost(self: &Self) -> Option<u32>` - The number of bytes occupied per pixel in a color attachment
- `fn target_component_alignment(self: &Self) -> Option<u32>` - See <https://gpuweb.github.io/gpuweb/#render-target-component-alignment>
- `fn components(self: &Self) -> u8` - Returns the number of components this format has.
- `fn components_with_aspect(self: &Self, aspect: TextureAspect) -> u8` - Returns the number of components this format has taking into account the `aspect`.
- `fn remove_srgb_suffix(self: &Self) -> TextureFormat` - Strips the `Srgb` suffix from the given texture format.
- `fn add_srgb_suffix(self: &Self) -> TextureFormat` - Adds an `Srgb` suffix to the given texture format, if the format supports it.
- `fn is_srgb(self: &Self) -> bool` - Returns `true` for srgb formats.
- `fn theoretical_memory_footprint(self: &Self, size: crate::Extent3d) -> u64` - Returns the theoretical memory footprint of a texture with the given format and dimensions.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`



## wgpu_types::texture::format::TextureFormatFeatureFlags

*Struct*

Feature flags for a texture format.

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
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
- `fn iter(self: &Self) -> $crate::iter::Iter<TextureFormatFeatureFlags>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<TextureFormatFeatureFlags>` - Yield a set of contained named flags values.
- `fn sample_count_supported(self: &Self, count: u32) -> bool` - Sample count supported by a given texture format.
- `fn supported_sample_counts(self: &Self) -> Vec<u32>` - A `Vec` of supported sample counts.

**Traits:** Copy, Eq, PublicFlags

**Trait Implementations:**

- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> TextureFormatFeatureFlags`
  - `fn all_named() -> TextureFormatFeatureFlags`
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: TextureFormatFeatureFlags) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`



## wgpu_types::texture::format::TextureFormatFeatures

*Struct*

Features supported by a given texture format

Features are defined by WebGPU specification unless [`Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES`] is enabled.

**Fields:**
- `allowed_usages: crate::TextureUsages` - Valid bits for `TextureDescriptor::Usage` provided for format creation.
- `flags: TextureFormatFeatureFlags` - Additional property flags for the format.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



