**bevy_text > font_loader**

# Module: font_loader

## Contents

**Structs**

- [`FontLoader`](#fontloader) - An [`AssetLoader`] for [`Font`]s, for use by the [`AssetServer`](bevy_asset::AssetServer)

**Enums**

- [`FontLoaderError`](#fontloadererror) - Possible errors that can be produced by [`FontLoader`]

---

## bevy_text::font_loader::FontLoader

*Struct*

An [`AssetLoader`] for [`Font`]s, for use by the [`AssetServer`](bevy_asset::AssetServer)

**Unit Struct**

**Trait Implementations:**

- **AssetLoader**
  - `fn load(self: &Self, reader: & mut dyn Reader, _settings: &(), _load_context: & mut LoadContext) -> Result<Font, <Self as >::Error>`
  - `fn extensions(self: &Self) -> &[&str]`
- **Default**
  - `fn default() -> Self`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`



## bevy_text::font_loader::FontLoaderError

*Enum*

Possible errors that can be produced by [`FontLoader`]

**Variants:**
- `Content` - The contents that could not be parsed
- `Io(std::io::Error)` - An [IO](std::io) Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: std::io::Error) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`



