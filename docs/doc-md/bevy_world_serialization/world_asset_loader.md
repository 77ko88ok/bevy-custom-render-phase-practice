**bevy_world_serialization > world_asset_loader**

# Module: world_asset_loader

## Contents

**Structs**

- [`WorldAssetLoader`](#worldassetloader) - Asset loader for a Bevy dynamic world (`.scn` / `.scn.ron`).

**Enums**

- [`WorldAssetLoaderError`](#worldassetloadererror) - Possible errors that can be produced by [`WorldAssetLoader`]

---

## bevy_world_serialization::world_asset_loader::WorldAssetLoader

*Struct*

Asset loader for a Bevy dynamic world (`.scn` / `.scn.ron`).

The loader handles assets serialized with [`DynamicWorld::serialize`].

**Trait Implementations:**

- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **FromWorld**
  - `fn from_world(world: & mut World) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **AssetLoader**
  - `fn load(self: &Self, reader: & mut dyn Reader, _settings: &(), load_context: & mut LoadContext) -> Result<<Self as >::Asset, <Self as >::Error>`
  - `fn extensions(self: &Self) -> &[&str]`



## bevy_world_serialization::world_asset_loader::WorldAssetLoaderError

*Enum*

Possible errors that can be produced by [`WorldAssetLoader`]

**Variants:**
- `Io(std::io::Error)` - An [IO Error](std::io::Error)
- `RonSpannedError(ron::error::SpannedError)` - A [RON Error](ron::error::SpannedError)

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: std::io::Error) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: ron::error::SpannedError) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



