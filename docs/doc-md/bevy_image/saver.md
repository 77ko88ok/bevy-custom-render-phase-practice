**bevy_image > saver**

# Module: saver

## Contents

**Structs**

- [`ImageSaver`](#imagesaver) - [`AssetSaver`] for images that can be saved by the `image` crate.
- [`ImageSaverSettings`](#imagesaversettings) - Settings for how to save an image.

**Enums**

- [`SaveImageError`](#saveimageerror) - An error while saving an image.
- [`SaveImageFormatSetting`](#saveimageformatsetting) - The setting for how to choose which file-format to use.

---

## bevy_image::saver::ImageSaver

*Struct*

[`AssetSaver`] for images that can be saved by the `image` crate.

Unlike `CompressedImageSaver`, this does not attempt to do any "texture optimization", like
compression (though some file formats intrinsically perform some compression, e.g., JPEG).

Some file formats do not support all texture formats (e.g., PNG does not support
[`TextureFormat::Rg8Unorm`]). In some cases, [`ImageSaver`] will convert the image to allow
writing as the requested file format.

**Unit Struct**

**Trait Implementations:**

- **AssetSaver**
  - `fn save(self: &Self, _writer: & mut bevy_asset::io::Writer, asset: bevy_asset::saver::SavedAsset<<Self as >::Asset>, settings: &<Self as >::Settings, asset_path: AssetPath) -> Result<ImageLoaderSettings, <Self as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`



## bevy_image::saver::ImageSaverSettings

*Struct*

Settings for how to save an image.

**Fields:**
- `format: SaveImageFormatSetting` - Defines the file format that the image will be saved as.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_image::saver::SaveImageError

*Enum*

An error while saving an image.

**Variants:**
- `MissingExtension(bevy_asset::AssetPath<'static>)` - Cannot deduce file format from extension because there is no extension.
- `UnknownExtension(String)` - Cannot deduce file format from extension since this extension is unknown. Holds the
- `ImageMissingData` - [`Image::data`] is [`None`], so there is no data to save. See
- `UnsupportedFormat(crate::ImageFormat)` - The image saver doesn't support the file format being requested.
- `UnsupportedSaveColorTypeForFormat(crate::ImageFormat, wgpu_types::TextureFormat)` - The image saver doesn't support the texture format of the image data for the image format.
- `ImageError(image::ImageError)` - The [`image`] crate returned an error.
- `IoError(std::io::Error)` - Writing the bytes returned an error.

**Trait Implementations:**

- **From**
  - `fn from(source: image::ImageError) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: std::io::Error) -> Self`



## bevy_image::saver::SaveImageFormatSetting

*Enum*

The setting for how to choose which file-format to use.

**Variants:**
- `FromExtension` - The file format to write will be deduced from the file path being written to.
- `Format(crate::ImageFormat)` - This is the explicit file format being written.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



