**skrifa > bitmap**

# Module: bitmap

## Contents

**Structs**

- [`BitmapGlyph`](#bitmapglyph) - An embedded bitmap glyph.
- [`BitmapStrike`](#bitmapstrike) - Set of embedded bitmap glyphs of a specific size.
- [`BitmapStrikes`](#bitmapstrikes) - Set of strikes, each containing embedded bitmaps of a single size.
- [`MaskData`](#maskdata) - A single channel alpha mask.

**Enums**

- [`BitmapData`](#bitmapdata) - Data content of a bitmap.
- [`BitmapFormat`](#bitmapformat) - The format (or table) containing the data backing a set of bitmap strikes.
- [`MaskDataDecodeError`](#maskdatadecodeerror) - Error type returned by [`MaskData::decode`] and [`MaskData::decode_to_slice`].
- [`Origin`](#origin) - The origin point for drawing a bitmap glyph.

---

## skrifa::bitmap::BitmapData

*Enum*

Data content of a bitmap.

**Generic Parameters:**
- 'a

**Variants:**
- `Bgra(&'a [u8])` - Uncompressed 32-bit color bitmap data, pre-multiplied in BGRA order
- `Png(&'a [u8])` - Compressed PNG bitmap data.
- `Mask(MaskData<'a>)` - Data representing a single channel alpha mask.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## skrifa::bitmap::BitmapFormat

*Enum*

The format (or table) containing the data backing a set of bitmap strikes.

**Variants:**
- `Sbix`
- `Cbdt`
- `Ebdt`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## skrifa::bitmap::BitmapGlyph

*Struct*

An embedded bitmap glyph.

**Generic Parameters:**
- 'a

**Fields:**
- `data: BitmapData<'a>` - The underlying data of the bitmap glyph.
- `bearing_x: f32` - Outer glyph bearings in the x direction, given in font units.
- `bearing_y: f32` - Outer glyph bearings in the y direction, given in font units.
- `inner_bearing_x: f32` - Inner glyph bearings in the x direction, given in pixels. This value should be scaled
- `inner_bearing_y: f32` - Inner glyph bearings in the y direction, given in pixels. This value should be scaled
- `ppem_x: f32` - The assumed pixels-per-em in the x direction.
- `ppem_y: f32` - The assumed pixels-per-em in the y direction.
- `advance: Option<f32>` - The horizontal advance width of the bitmap glyph in pixels, if given.
- `width: u32` - The number of columns in the bitmap.
- `height: u32` - The number of rows in the bitmap.
- `placement_origin: Origin` - The placement origin of the bitmap.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## skrifa::bitmap::BitmapStrike

*Struct*

Set of embedded bitmap glyphs of a specific size.

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`

**Methods:**

- `fn ppem(self: &Self) -> f32` - Returns the pixels-per-em (size) of this strike.
- `fn get(self: &Self, glyph_id: GlyphId) -> Option<BitmapGlyph<'a>>` - Returns a bitmap glyph for the given identifier, if available.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## skrifa::bitmap::BitmapStrikes

*Struct*

Set of strikes, each containing embedded bitmaps of a single size.

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`

**Methods:**

- `fn new(font: &FontRef<'a>) -> Self` - Creates a new `BitmapStrikes` for the given font.
- `fn with_format(font: &FontRef<'a>, format: BitmapFormat) -> Option<Self>` - Creates a new `BitmapStrikes` for the given font and format.
- `fn format(self: &Self) -> Option<BitmapFormat>` - Returns the format representing the underlying table for this set of
- `fn len(self: &Self) -> usize` - Returns the number of available strikes.
- `fn is_empty(self: &Self) -> bool` - Returns true if there are no available strikes.
- `fn get(self: &Self, index: usize) -> Option<BitmapStrike<'a>>` - Returns the strike at the given index.
- `fn glyph_for_size(self: &Self, size: Size, glyph_id: GlyphId) -> Option<BitmapGlyph<'a>>` - Returns the best matching glyph for the given size and glyph
- `fn iter(self: &Self) -> impl Trait` - Returns an iterator over all available strikes.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## skrifa::bitmap::MaskData

*Struct*

A single channel alpha mask.

**Generic Parameters:**
- 'a

**Fields:**
- `bpp: u8` - Number of bits-per-pixel. Always 1, 2, 4 or 8.
- `is_packed: bool` - True if each row of the data is bit-aligned. Otherwise, each row
- `data: &'a [u8]` - Raw bitmap data.

**Methods:**

- `fn decode_to_slice(self: &Self, width: u32, height: u32, dst: & mut [u8]) -> Result<(), MaskDataDecodeError>` - Decodes the raw packed bitmap data into 8-bit-per-pixel values,
- `fn decode(self: &Self, width: u32, height: u32) -> Result<Vec<u8>, MaskDataDecodeError>` - Decodes the raw packed bitmap data into 8-bit-per-pixel values.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## skrifa::bitmap::MaskDataDecodeError

*Enum*

Error type returned by [`MaskData::decode`] and [`MaskData::decode_to_slice`].

**Variants:**
- `SizeOverflow` - The width and height product overflows `usize`.
- `InvalidDimensions` - The data buffer is too small for the given dimensions and bit depth.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## skrifa::bitmap::Origin

*Enum*

The origin point for drawing a bitmap glyph.

**Variants:**
- `TopLeft` - The origin is in the top-left.
- `BottomLeft` - The origin is in the bottom-left.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



