**bevy_image > hdr_texture_loader**

# Module: hdr_texture_loader

## Contents

**Structs**

- [`HdrTextureLoader`](#hdrtextureloader) - Loads HDR textures as Texture assets
- [`HdrTextureLoaderSettings`](#hdrtextureloadersettings) - Settings for [`HdrTextureLoader`].

**Enums**

- [`HdrTextureLoaderError`](#hdrtextureloadererror) - Possible errors that can be produced by [`HdrTextureLoader`]

---

## bevy_image::hdr_texture_loader::HdrTextureLoader

*Struct*

Loads HDR textures as Texture assets

**Unit Struct**

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **AssetLoader**
  - `fn load(self: &Self, reader: & mut dyn Reader, settings: &<Self as >::Settings, _load_context: & mut LoadContext) -> Result<Image, <Self as >::Error>`
  - `fn extensions(self: &Self) -> &[&str]`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_image::hdr_texture_loader::HdrTextureLoaderError

*Enum*

Possible errors that can be produced by [`HdrTextureLoader`]

**Variants:**
- `Io(std::io::Error)` - I/O Error.
- `Image(image::ImageError)` - Failed to decode the texture.

**Trait Implementations:**

- **From**
  - `fn from(source: std::io::Error) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: image::ImageError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_image::hdr_texture_loader::HdrTextureLoaderSettings

*Struct*

Settings for [`HdrTextureLoader`].

**Fields:**
- `asset_usage: bevy_asset::RenderAssetUsages` - Where the asset will be used - see the docs on [`RenderAssetUsages`] for details.

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



