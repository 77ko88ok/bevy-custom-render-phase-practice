**png > common**

# Module: common

## Contents

**Structs**

- [`AnimationControl`](#animationcontrol) - Animation control information
- [`CodingIndependentCodePoints`](#codingindependentcodepoints) - Coding-independent code points (cICP) specify the color space (primaries),
- [`ContentLightLevelInfo`](#contentlightlevelinfo) - Content light level information of HDR content.
- [`FrameControl`](#framecontrol) - Frame control information
- [`Info`](#info) - PNG info struct
- [`MasteringDisplayColorVolume`](#masteringdisplaycolorvolume) - Mastering Display Color Volume (mDCV) used at the point of content creation,
- [`ParameterError`](#parametererror)
- [`PixelDimensions`](#pixeldimensions) - Pixel dimensions information
- [`ScaledFloat`](#scaledfloat) - An unsigned integer scaled version of a floating point value,
- [`SourceChromaticities`](#sourcechromaticities) - Chromaticities of the color space primaries
- [`Transformations`](#transformations) - Output transformations

**Enums**

- [`BitDepth`](#bitdepth) - Bit depth of the PNG file.
- [`BlendOp`](#blendop) - How pixels are written into the buffer.
- [`ColorType`](#colortype) - Describes how a pixel is encoded.
- [`Compression`](#compression) - The type and strength of applied compression.
- [`DeflateCompression`](#deflatecompression) - Advanced compression settings with more customization options than [`Compression`].
- [`DisposeOp`](#disposeop) - How to reset buffer of an animated png (APNG) at the end of a frame.
- [`SrgbRenderingIntent`](#srgbrenderingintent) - The rendering intent for an sRGB image.
- [`Unit`](#unit) - Physical unit of the pixel dimensions

---

## png::common::AnimationControl

*Struct*

Animation control information

**Fields:**
- `num_frames: u32` - Number of frames
- `num_plays: u32` - Number of times to loop this APNG.  0 indicates infinite looping.

**Methods:**

- `fn encode<W>(self: Self, w: & mut W) -> result::Result<(), EncodingError>`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## png::common::BitDepth

*Enum*

Bit depth of the PNG file.
Specifies the number of bits per sample.

**Variants:**
- `One`
- `Two`
- `Four`
- `Eight`
- `Sixteen`

**Methods:**

- `fn from_u8(n: u8) -> Option<BitDepth>` - u8 -> Self. Temporary solution until Rust provides a canonical one.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## png::common::BlendOp

*Enum*

How pixels are written into the buffer.

**Variants:**
- `Source` - Pixels overwrite the value at their position.
- `Over` - The new pixels are blended into the current state based on alpha.

**Methods:**

- `fn from_u8(n: u8) -> Option<BlendOp>` - u8 -> Self. Using enum_primitive or transmute is probably the right thing but this will do for now.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## png::common::CodingIndependentCodePoints

*Struct*

Coding-independent code points (cICP) specify the color space (primaries),
transfer function, matrix coefficients and scaling factor of the image using
the code points specified in [ITU-T-H.273](https://www.itu.int/rec/T-REC-H.273).

See https://www.w3.org/TR/png-3/#cICP-chunk for more details.

**Fields:**
- `color_primaries: u8` - Id number of the color primaries defined in
- `transfer_function: u8` - Id number of the transfer characteristics defined in
- `matrix_coefficients: u8` - Id number of the matrix coefficients defined in
- `is_video_full_range_image: bool` - Whether the image is

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## png::common::ColorType

*Enum*

Describes how a pixel is encoded.

**Variants:**
- `Grayscale` - 1 grayscale sample.
- `Rgb` - 1 red sample, 1 green sample, 1 blue sample.
- `Indexed` - 1 sample for the palette index.
- `GrayscaleAlpha` - 1 grayscale sample, then 1 alpha sample.
- `Rgba` - 1 red sample, 1 green sample, 1 blue sample, and finally, 1 alpha sample.

**Methods:**

- `fn samples(self: Self) -> usize` - Returns the number of samples used per pixel encoded in this way.
- `fn from_u8(n: u8) -> Option<ColorType>` - u8 -> Self. Temporary solution until Rust provides a canonical one.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## png::common::Compression

*Enum*

The type and strength of applied compression.

This is a simple, high-level interface that will automatically choose
the appropriate DEFLATE compression mode and PNG filter.

If you need more control over the encoding parameters,
you can set the [`DeflateCompression`] and [`Filter`] manually.

**Variants:**
- `NoCompression` - No compression whatsoever. Fastest, but results in large files.
- `Fastest` - Extremely fast but light compression.
- `Fast` - Extremely fast compression with a decent compression ratio.
- `Balanced` - Balances encoding speed and compression ratio
- `High` - Spend much more time to produce a slightly smaller file than with `Balanced`.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## png::common::ContentLightLevelInfo

*Struct*

Content light level information of HDR content.

See https://www.w3.org/TR/png-3/#cLLI-chunk for more details.

**Fields:**
- `max_content_light_level: u32` - Maximum Content Light Level indicates the maximum light level of any
- `max_frame_average_light_level: u32` - Maximum Frame Average Light Level indicates the maximum value of the

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## png::common::DeflateCompression

*Enum*

Advanced compression settings with more customization options than [`Compression`].

Note that this setting only affects DEFLATE compression.
Another setting that influences the compression ratio and lets you choose
between encoding speed and compression ratio is the [`Filter`].

### Stability guarantees

The implementation details of DEFLATE compression may evolve over time,
even without a semver-breaking change to the version of `png` crate.

If a certain compression setting is superseded by other options,
it may be marked deprecated and remapped to a different option.
You will see a deprecation notice when compiling code relying on such options.

**Variants:**
- `NoCompression` - Do not compress the data at all.
- `FdeflateUltraFast` - Excellent for creating lightly compressed PNG images very quickly.
- `Level(u8)` - Compression level between 1 and 9, where higher values mean better compression at the cost of

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## png::common::DisposeOp

*Enum*

How to reset buffer of an animated png (APNG) at the end of a frame.

**Variants:**
- `None` - Leave the buffer unchanged.
- `Background` - Clear buffer with the background color.
- `Previous` - Reset the buffer to the state before the current frame.

**Methods:**

- `fn from_u8(n: u8) -> Option<DisposeOp>` - u8 -> Self. Using enum_primitive or transmute is probably the right thing but this will do for now.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## png::common::FrameControl

*Struct*

Frame control information

**Fields:**
- `sequence_number: u32` - Sequence number of the animation chunk, starting from 0
- `width: u32` - Width of the following frame
- `height: u32` - Height of the following frame
- `x_offset: u32` - X position at which to render the following frame
- `y_offset: u32` - Y position at which to render the following frame
- `delay_num: u16` - Frame delay fraction numerator
- `delay_den: u16` - Frame delay fraction denominator
- `dispose_op: DisposeOp` - Type of frame area disposal to be done after rendering this frame
- `blend_op: BlendOp` - Type of frame area rendering for this frame

**Methods:**

- `fn set_seq_num(self: & mut Self, s: u32)`
- `fn inc_seq_num(self: & mut Self, i: u32)`
- `fn encode<W>(self: Self, w: & mut W) -> result::Result<(), EncodingError>`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> FrameControl`



## png::common::Info

*Struct*

PNG info struct

**Generic Parameters:**
- 'a

**Fields:**
- `width: u32`
- `height: u32`
- `bit_depth: BitDepth`
- `color_type: ColorType` - How colors are stored in the image.
- `interlaced: bool`
- `sbit: Option<std::borrow::Cow<'a, [u8]>>` - The image's `sBIT` chunk, if present; contains significant bits of the sample.
- `trns: Option<std::borrow::Cow<'a, [u8]>>` - The image's `tRNS` chunk, if present; contains the alpha channel of the image's palette, 1 byte per entry.
- `pixel_dims: Option<PixelDimensions>`
- `palette: Option<std::borrow::Cow<'a, [u8]>>` - The image's `PLTE` chunk, if present; contains the RGB channels (in that order) of the image's palettes, 3 bytes per entry (1 per channel).
- `gama_chunk: Option<ScaledFloat>` - The contents of the image's gAMA chunk, if present.
- `chrm_chunk: Option<SourceChromaticities>` - The contents of the image's `cHRM` chunk, if present.
- `bkgd: Option<std::borrow::Cow<'a, [u8]>>` - The contents of the image's `bKGD` chunk, if present.
- `frame_control: Option<FrameControl>`
- `animation_control: Option<AnimationControl>`
- `source_gamma: Option<ScaledFloat>` - Gamma of the source system.
- `source_chromaticities: Option<SourceChromaticities>` - Chromaticities of the source system.
- `srgb: Option<SrgbRenderingIntent>` - The rendering intent of an SRGB image.
- `icc_profile: Option<std::borrow::Cow<'a, [u8]>>` - The ICC profile for the image.
- `coding_independent_code_points: Option<CodingIndependentCodePoints>` - The coding-independent code points for video signal type identification of the image.
- `mastering_display_color_volume: Option<MasteringDisplayColorVolume>` - The mastering display color volume for the image.
- `content_light_level: Option<ContentLightLevelInfo>` - The content light information for the image.
- `exif_metadata: Option<std::borrow::Cow<'a, [u8]>>` - The EXIF metadata for the image.
- `uncompressed_latin1_text: Vec<crate::text_metadata::TEXtChunk>` - tEXt field
- `compressed_latin1_text: Vec<crate::text_metadata::ZTXtChunk>` - zTXt field
- `utf8_text: Vec<crate::text_metadata::ITXtChunk>` - iTXt field

**Methods:**

- `fn with_size(width: u32, height: u32) -> Self` - A utility constructor for a default info with width and height.
- `fn size(self: &Self) -> (u32, u32)` - Size of the image, width then height.
- `fn is_animated(self: &Self) -> bool` - Returns true if the image is an APNG image.
- `fn animation_control(self: &Self) -> Option<&AnimationControl>` - Returns the frame control information of the image.
- `fn frame_control(self: &Self) -> Option<&FrameControl>` - Returns the frame control information of the current frame
- `fn bits_per_pixel(self: &Self) -> usize` - Returns the number of bits per pixel.
- `fn bytes_per_pixel(self: &Self) -> usize` - Returns the number of bytes per pixel.
- `fn raw_bytes(self: &Self) -> usize` - Returns the number of bytes needed for one deinterlaced image.
- `fn raw_row_length(self: &Self) -> usize` - Returns the number of bytes needed for one deinterlaced row.
- `fn raw_row_length_from_width(self: &Self, width: u32) -> usize` - Returns the number of bytes needed for one deinterlaced row of width `width`.
- `fn gamma(self: &Self) -> Option<ScaledFloat>` - Gamma dependent on sRGB chunk
- `fn chromaticities(self: &Self) -> Option<SourceChromaticities>` - Chromaticities dependent on sRGB chunk

**Trait Implementations:**

- **Default**
  - `fn default() -> Info<'static>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## png::common::MasteringDisplayColorVolume

*Struct*

Mastering Display Color Volume (mDCV) used at the point of content creation,
as specified in [SMPTE-ST-2086](https://ieeexplore.ieee.org/stamp/stamp.jsp?arnumber=8353899).

See https://www.w3.org/TR/png-3/#mDCV-chunk for more details.

**Fields:**
- `chromaticities: SourceChromaticities` - Mastering display chromaticities.
- `max_luminance: u32` - Mastering display maximum luminance.
- `min_luminance: u32` - Mastering display minimum luminance.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## png::common::ParameterError

*Struct*

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut fmt::Formatter) -> fmt::Result`



## png::common::PixelDimensions

*Struct*

Pixel dimensions information

**Fields:**
- `xppu: u32` - Pixels per unit, X axis
- `yppu: u32` - Pixels per unit, Y axis
- `unit: Unit` - Either *Meter* or *Unspecified*

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## png::common::ScaledFloat

*Struct*

An unsigned integer scaled version of a floating point value,
equivalent to an integer quotient with [fixed denominator][ScaledFloat::SCALING]).

**Tuple Struct**: `()`

**Methods:**

- `fn in_range(value: f32) -> bool` - Gets whether the value is within the clamped range of this type.
- `fn exact(value: f32) -> bool` - Gets whether the value can be exactly converted in round-trip.
- `fn new(value: f32) -> Self` - Slightly inaccurate scaling and quantization.
- `fn from_scaled(val: u32) -> Self` - Fully accurate construction from a value scaled as per specification.
- `fn into_scaled(self: Self) -> u32` - Get the accurate encoded value.
- `fn into_value(self: Self) -> f32` - Get the unscaled value as a floating point.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## png::common::SourceChromaticities

*Struct*

Chromaticities of the color space primaries

**Fields:**
- `white: (ScaledFloat, ScaledFloat)`
- `red: (ScaledFloat, ScaledFloat)`
- `green: (ScaledFloat, ScaledFloat)`
- `blue: (ScaledFloat, ScaledFloat)`

**Methods:**

- `fn new(white: (f32, f32), red: (f32, f32), green: (f32, f32), blue: (f32, f32)) -> Self`
- `fn to_be_bytes(self: Self) -> [u8; 32]`
- `fn encode<W>(self: Self, w: & mut W) -> result::Result<(), EncodingError>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## png::common::SrgbRenderingIntent

*Enum*

The rendering intent for an sRGB image.

Presence of this data also indicates that the image conforms to the sRGB color space.

**Variants:**
- `Perceptual` - For images preferring good adaptation to the output device gamut at the expense of colorimetric accuracy, such as photographs.
- `RelativeColorimetric` - For images requiring colour appearance matching (relative to the output device white point), such as logos.
- `Saturation` - For images preferring preservation of saturation at the expense of hue and lightness, such as charts and graphs.
- `AbsoluteColorimetric` - For images requiring preservation of absolute colorimetry, such as previews of images destined for a different output device (proofs).

**Methods:**

- `fn encode<W>(self: Self, w: & mut W) -> result::Result<(), EncodingError>`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## png::common::Transformations

*Struct*

Output transformations

Many flags from libpng are not yet supported. A PR discussing/adding them would be nice.

   ```c
   /// Discard the alpha channel
   const STRIP_ALPHA         = 0x0002; // read only
   /// Expand 1; 2 and 4-bit samples to bytes
   const PACKING             = 0x0004; // read and write
   /// Change order of packed pixels to LSB first
   const PACKSWAP            = 0x0008; // read and write
   /// Invert monochrome images
   const INVERT_MONO         = 0x0020; // read and write
   /// Normalize pixels to the sBIT depth
   const SHIFT               = 0x0040; // read and write
   /// Flip RGB to BGR; RGBA to BGRA
   const BGR                 = 0x0080; // read and write
   /// Flip RGBA to ARGB or GA to AG
   const SWAP_ALPHA          = 0x0100; // read and write
   /// Byte-swap 16-bit samples
   const SWAP_ENDIAN         = 0x0200; // read and write
   /// Change alpha from opacity to transparency
   const INVERT_ALPHA        = 0x0400; // read and write
   const STRIP_FILLER        = 0x0800; // write only
   const STRIP_FILLER_BEFORE = 0x0800; // write only
   const STRIP_FILLER_AFTER  = 0x1000; // write only
   const GRAY_TO_RGB         = 0x2000; // read only
   const EXPAND_16           = 0x4000; // read only
   /// Similar to STRIP_16 but in libpng considering gamma?
   /// Not entirely sure the documentation says it is more
   /// accurate but doesn't say precisely how.
   const SCALE_16            = 0x8000; // read only
   ```
    

**Tuple Struct**: `()`

**Methods:**

- `fn normalize_to_color8() -> Transformations` - Transform every input to 8bit grayscale or color.
- `fn iter(self: &Self) -> $crate::iter::Iter<Transformations>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<Transformations>` - Yield a set of contained named flags values.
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

**Traits:** PublicFlags, Copy, Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **BitOr**
  - `fn bitor(self: Self, other: Transformations) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Transformations`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> Transformations`
  - `fn all_named() -> Transformations`



## png::common::Unit

*Enum*

Physical unit of the pixel dimensions

**Variants:**
- `Unspecified`
- `Meter`

**Methods:**

- `fn from_u8(n: u8) -> Option<Unit>` - u8 -> Self. Temporary solution until Rust provides a canonical one.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



