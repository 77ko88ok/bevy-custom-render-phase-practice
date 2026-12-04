**bevy_image > image > Image**

# Module: image::Image

## Contents

**Functions**

- [`convert`](#convert) - Convert a texture from a format to another. Only a few formats are
- [`get_color_at`](#get_color_at) - Read the color of a specific pixel (2D texture).
- [`new`](#new) - Creates a new image from raw binary data and the corresponding metadata.
- [`resize`](#resize) - Resizes the image to the new size, by removing information or appending 0 to the `data`.
- [`resize_in_place`](#resize_in_place) - Resizes the image to the new size, keeping the pixel data intact, anchored at the top-left.
- [`set_color_at`](#set_color_at) - Change the color of a specific pixel (2D texture).
- [`try_into_dynamic`](#try_into_dynamic) - Convert a [`Image`] to a [`DynamicImage`]. Useful for editing image

---

## bevy_image::image::Image::convert

*Function*

Convert a texture from a format to another. Only a few formats are
supported as input and output:
- `TextureFormat::R8Unorm`
- `TextureFormat::Rg8Unorm`
- `TextureFormat::Rgba8UnormSrgb`

To get [`Image`] as a [`image::DynamicImage`] see:
[`Image::try_into_dynamic`].

```rust
fn convert(self: &Self, new_format: TextureFormat) -> Option<Self>
```



## bevy_image::image::Image::get_color_at

*Function*

Read the color of a specific pixel (2D texture).

This function will find the raw byte data of a specific pixel and
decode it into a user-friendly [`Color`] struct for you.

Supports many of the common [`TextureFormat`]s:
 - RGBA/BGRA 8-bit unsigned integer, both sRGB and Linear
 - 16-bit and 32-bit unsigned integer
 - 16-bit and 32-bit float

Be careful: as the data is converted to [`Color`] (which uses `f32` internally),
there may be issues with precision when using non-f32 [`TextureFormat`]s.
If you read a value you previously wrote using `set_color_at`, it will not match.
If you are working with a 32-bit integer [`TextureFormat`], the value will be
inaccurate (as `f32` does not have enough bits to represent it exactly).

Single channel (R) formats are assumed to represent grayscale, so the value
will be copied to all three RGB channels in the resulting [`Color`].

Other [`TextureFormat`]s are unsupported, such as:
 - block-compressed formats
 - non-byte-aligned formats like 10-bit
 - signed integer formats

```rust
fn get_color_at(self: &Self, x: u32, y: u32) -> Result<Color, TextureAccessError>
```



## bevy_image::image::Image::new

*Function*

Creates a new image from raw binary data and the corresponding metadata.

# Panics
Panics if the length of the `data`, volume of the `size` and the size of the `format`
do not match.

```rust
fn new(size: Extent3d, dimension: TextureDimension, data: Vec<u8>, format: TextureFormat, asset_usage: RenderAssetUsages) -> Self
```



## bevy_image::image::Image::resize

*Function*

Resizes the image to the new size, by removing information or appending 0 to the `data`.
Does not properly scale the contents of the image.

If you need to keep pixel data intact, use [`Image::resize_in_place`].

```rust
fn resize(self: & mut Self, size: Extent3d)
```



## bevy_image::image::Image::resize_in_place

*Function*

Resizes the image to the new size, keeping the pixel data intact, anchored at the top-left.
When growing, the new space is filled with 0. When shrinking, the image is clipped.

For faster resizing when keeping pixel data intact is not important, use [`Image::resize`].

```rust
fn resize_in_place(self: & mut Self, new_size: Extent3d)
```



## bevy_image::image::Image::set_color_at

*Function*

Change the color of a specific pixel (2D texture).

This function will find the raw byte data of a specific pixel and
change it according to a [`Color`] you provide. The [`Color`] struct
will be encoded into the [`Image`]'s [`TextureFormat`].

Supports many of the common [`TextureFormat`]s:
 - RGBA/BGRA 8-bit unsigned integer, both sRGB and Linear
 - 16-bit and 32-bit unsigned integer (with possibly-limited precision, as [`Color`] uses `f32`)
 - 16-bit and 32-bit float

Be careful: writing to non-f32 [`TextureFormat`]s is lossy! The data has to be converted,
so if you read it back using `get_color_at`, the `Color` you get will not equal the value
you used when writing it using this function.

For RG formats, only the respective values from the linear RGB [`Color`] will be used.

For R formats the linear RGB [`Color`] will be converted to grayscale
and the R channel will be the luminance.

Other [`TextureFormat`]s are unsupported, such as:
 - block-compressed formats
 - non-byte-aligned formats like 10-bit
 - signed integer formats

```rust
fn set_color_at(self: & mut Self, x: u32, y: u32, color: Color) -> Result<(), TextureAccessError>
```



## bevy_image::image::Image::try_into_dynamic

*Function*

Convert a [`Image`] to a [`DynamicImage`]. Useful for editing image
data. Not all [`TextureFormat`] are covered, therefore it will return an
error if the format is unsupported. Supported formats are:
- `TextureFormat::R8Unorm`
- `TextureFormat::Rg8Unorm`
- `TextureFormat::Rgba8UnormSrgb`
- `TextureFormat::Bgra8UnormSrgb`
- `TextureFormat::Rgba16Float`, converted to [`DynamicImage::ImageRgba32F`]
- `TextureFormat::Rgba32Float`

To convert [`Image`] to a different format see: [`Image::convert`].

```rust
fn try_into_dynamic(self: Self) -> Result<DynamicImage, IntoDynamicImageError>
```



