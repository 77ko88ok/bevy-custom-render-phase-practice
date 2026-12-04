**bevy_image > image_texture_conversion**

# Module: image_texture_conversion

## Contents

**Enums**

- [`IntoDynamicImageError`](#intodynamicimageerror) - Errors that occur while converting an [`Image`] into a [`DynamicImage`]

---

## bevy_image::image_texture_conversion::IntoDynamicImageError

*Enum*

Errors that occur while converting an [`Image`] into a [`DynamicImage`]

**Variants:**
- `UnsupportedFormat(wgpu_types::TextureFormat)` - Conversion into dynamic image not supported for source format.
- `UnknownConversionError(wgpu_types::TextureFormat)` - Encountered an unknown error during conversion.
- `UninitializedImage` - Tried to convert an image that has no texture data

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



