**bevy_image > image_loader**

# Module: image_loader

## Contents

**Structs**

- [`FileTextureError`](#filetextureerror) - An error that occurs when loading a texture from a file.
- [`ImageLoader`](#imageloader) - Loader for images that can be read by the `image` crate.
- [`ImageLoaderSettings`](#imageloadersettings) - Settings for loading an [`Image`] using an [`ImageLoader`].

**Enums**

- [`ImageArrayLayout`](#imagearraylayout) - How to interpret the image as an array of textures.
- [`ImageFormatSetting`](#imageformatsetting) - How to determine an image's format when loading.
- [`ImageLoaderError`](#imageloadererror) - An error when loading an image using [`ImageLoader`].

---

## bevy_image::image_loader::FileTextureError

*Struct*

An error that occurs when loading a texture from a file.

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_image::image_loader::ImageArrayLayout

*Enum*

How to interpret the image as an array of textures.

**Variants:**
- `RowCount{ rows: u32 }` - Interpret the image as a vertical stack of *n* images.
- `RowHeight{ pixels: u32 }` - Interpret the image as a vertical stack of images, each *n* pixels tall.
- `GridCount{ columns: u32, rows: u32 }` - Interpret the image as a grid of images, with **n** columns and rows.
- `GridSize{ tile_width_pixels: u32, tile_height_pixels: u32 }` - Interpret the image as a grid of images where each tile is **n** pixels wide/tall.

**Traits:** Copy

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_image::image_loader::ImageFormatSetting

*Enum*

How to determine an image's format when loading.

**Variants:**
- `FromExtension` - Determine the image format from its file extension.
- `Format(crate::ImageFormat)` - Declare the image format explicitly.
- `Guess` - Guess the image format by looking for magic bytes at the

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## bevy_image::image_loader::ImageLoader

*Struct*

Loader for images that can be read by the `image` crate.

**Methods:**

- `fn new(supported_compressed_formats: CompressedImageFormats) -> Self` - Creates a new image loader that supports the provided formats.

**Trait Implementations:**

- **AssetLoader**
  - `fn load(self: &Self, reader: & mut dyn Reader, settings: &ImageLoaderSettings, load_context: & mut LoadContext) -> Result<Image, <Self as >::Error>`
  - `fn extensions(self: &Self) -> &[&str]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`



## bevy_image::image_loader::ImageLoaderError

*Enum*

An error when loading an image using [`ImageLoader`].

**Variants:**
- `Io(std::io::Error)` - An error occurred while trying to load the image bytes.
- `FileTexture(FileTextureError)` - An error occurred while trying to decode the image bytes.
- `ArrayLayout(crate::TextureReinterpretationError)` - An error occurred while trying to interpret the image bytes as an array texture.

**Trait Implementations:**

- **From**
  - `fn from(source: std::io::Error) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: FileTextureError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: TextureReinterpretationError) -> Self`



## bevy_image::image_loader::ImageLoaderSettings

*Struct*

Settings for loading an [`Image`] using an [`ImageLoader`].

**Fields:**
- `format: ImageFormatSetting` - How to determine the image's container format.
- `texture_format: Option<wgpu_types::TextureFormat>` - Forcibly use a specific [`wgpu_types::TextureFormat`].
- `is_srgb: bool` - Specifies whether image data is linear
- `sampler: super::ImageSampler` - [`ImageSampler`] to use when rendering - this does
- `asset_usage: bevy_asset::RenderAssetUsages` - Where the asset will be used - see the docs on
- `array_layout: Option<ImageArrayLayout>` - Interpret the image as an array of images. This is
- `expand_grayscale: bool` - Whether to expand grayscale images to RGBA.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Default**
  - `fn default() -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



