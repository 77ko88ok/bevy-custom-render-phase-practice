**bevy_asset > meta**

# Module: meta

## Contents

**Structs**

- [`AssetMeta`](#assetmeta) - Asset metadata that informs how an [`Asset`] should be handled by the asset system.
- [`AssetMetaMinimal`](#assetmetaminimal) - This is a minimal counterpart to [`AssetMeta`] that exists to speed up (or enable) serialization in cases where the whole [`AssetMeta`] isn't
- [`ProcessDependencyInfo`](#processdependencyinfo) - Information about a dependency used to process an asset. This is used to determine whether an asset's "process dependency"
- [`ProcessedInfo`](#processedinfo) - Info produced by the [`AssetProcessor`] for a given processed asset. This is used to determine if an
- [`ProcessedInfoMinimal`](#processedinfominimal) - This is a minimal counterpart to [`ProcessedInfo`] that exists to speed up serialization in cases where the whole [`ProcessedInfo`] isn't

**Enums**

- [`AssetAction`](#assetaction) - Configures how an asset source file should be handled by the asset system.
- [`AssetActionMinimal`](#assetactionminimal) - This is a minimal counterpart to [`AssetAction`] that exists to speed up (or enable) serialization in cases where the whole [`AssetAction`]

**Traits**

- [`AssetMetaDyn`](#assetmetadyn) - A dynamic type-erased counterpart to [`AssetMeta`] that enables passing around and interacting with [`AssetMeta`] without knowing
- [`Settings`](#settings) - Settings used by the asset system, such as by [`AssetLoader`], [`Process`], and [`AssetSaver`]

**Constants**

- [`META_FORMAT_VERSION`](#meta_format_version) - The version of the metadata format being used.

**Type Aliases**

- [`AssetHash`](#assethash) - This type alias records the size of an asset hash.
- [`MetaTransform`](#metatransform)

---

## bevy_asset::meta::AssetAction

*Enum*

Configures how an asset source file should be handled by the asset system.

**Generic Parameters:**
- LoaderSettings
- ProcessSettings

**Variants:**
- `Load{ loader: alloc::String, settings: LoaderSettings }` - Load the asset with the given loader and settings
- `Process{ processor: alloc::String, settings: ProcessSettings }` - Process the asset with the given processor and settings.
- `Ignore` - Do nothing with the asset

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



## bevy_asset::meta::AssetActionMinimal

*Enum*

This is a minimal counterpart to [`AssetAction`] that exists to speed up (or enable) serialization in cases where the whole [`AssetAction`]
isn't necessary.

**Variants:**
- `Load{ loader: alloc::String }` - Load the asset with the given loader.
- `Process{ processor: alloc::String }` - Process the asset with the given processor.
- `Ignore` - Do nothing with the asset

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## bevy_asset::meta::AssetHash

*Type Alias*: `[u8; 32]`

This type alias records the size of an asset hash.



## bevy_asset::meta::AssetMeta

*Struct*

Asset metadata that informs how an [`Asset`] should be handled by the asset system.

`L` is the [`AssetLoader`] (if one is configured) for the [`AssetAction`]. This can be `()` if it is not required.
`P` is the [`Process`] processor, if one is configured for the [`AssetAction`]. This can be `()` if it is not required.

**Generic Parameters:**
- L
- P

**Fields:**
- `meta_format_version: alloc::String` - The version of the meta format being used. This will change whenever a breaking change is made to
- `processed_info: Option<ProcessedInfo>` - Information produced by the [`AssetProcessor`] _after_ processing this asset.
- `asset: AssetAction<<L as >::Settings, <P as >::Settings>` - How to handle this asset in the asset system. See [`AssetAction`].

**Methods:**

- `fn new(asset: AssetAction<<L as >::Settings, <P as >::Settings>) -> Self`
- `fn deserialize(bytes: &[u8]) -> Result<Self, DeserializeMetaError>` - Deserializes the given serialized byte representation of the asset meta.

**Trait Implementations:**

- **AssetMetaDyn**
  - `fn loader_settings(self: &Self) -> Option<&dyn Settings>`
  - `fn loader_settings_mut(self: & mut Self) -> Option<& mut dyn Settings>`
  - `fn process_settings(self: &Self) -> Option<&dyn Settings>`
  - `fn serialize(self: &Self) -> Vec<u8>`
  - `fn processed_info(self: &Self) -> &Option<ProcessedInfo>`
  - `fn processed_info_mut(self: & mut Self) -> & mut Option<ProcessedInfo>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## bevy_asset::meta::AssetMetaDyn

*Trait*

A dynamic type-erased counterpart to [`AssetMeta`] that enables passing around and interacting with [`AssetMeta`] without knowing
its type.

**Methods:**

- `loader_settings`: Returns a reference to the [`AssetLoader`] settings, if they exist.
- `loader_settings_mut`: Returns a mutable reference to the [`AssetLoader`] settings, if they exist.
- `process_settings`: Returns a reference to the [`Process`] settings, if they exist.
- `serialize`: Serializes the internal [`AssetMeta`].
- `processed_info`: Returns a reference to the [`ProcessedInfo`] if it exists.
- `processed_info_mut`: Returns a mutable reference to the [`ProcessedInfo`] if it exists.



## bevy_asset::meta::AssetMetaMinimal

*Struct*

This is a minimal counterpart to [`AssetMeta`] that exists to speed up (or enable) serialization in cases where the whole [`AssetMeta`] isn't
necessary.

**Fields:**
- `asset: AssetActionMinimal`

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



## bevy_asset::meta::META_FORMAT_VERSION

*Constant*: `&str`

The version of the metadata format being used.
It is included in every metadata entry.

This constant will be updated whenever a breaking change is made to the format.



## bevy_asset::meta::MetaTransform

*Type Alias*: `alloc::boxed::Box<dyn Fn>`



## bevy_asset::meta::ProcessDependencyInfo

*Struct*

Information about a dependency used to process an asset. This is used to determine whether an asset's "process dependency"
has changed.

**Fields:**
- `full_hash: AssetHash` - A hash of the dependency's `.meta` data and [`ProcessedInfo`] information.
- `path: crate::AssetPath<'static>`

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_asset::meta::ProcessedInfo

*Struct*

Info produced by the [`AssetProcessor`] for a given processed asset. This is used to determine if an
asset source file (or its dependencies) has changed.

[`AssetProcessor`]: crate::processor::AssetProcessor

**Fields:**
- `hash: AssetHash` - A hash of the asset bytes and the asset `.meta` data
- `full_hash: AssetHash` - A hash of the asset bytes, the asset .meta data, and the `full_hash` of every `process_dependency`
- `process_dependencies: alloc::vec::Vec<ProcessDependencyInfo>` - Information about the "process dependencies" used to process this asset.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_asset::meta::ProcessedInfoMinimal

*Struct*

This is a minimal counterpart to [`ProcessedInfo`] that exists to speed up serialization in cases where the whole [`ProcessedInfo`] isn't
necessary.

**Fields:**
- `processed_info: Option<ProcessedInfo>` - Info produced by the [`AssetProcessor`] for a given processed asset.

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



## bevy_asset::meta::Settings

*Trait*

Settings used by the asset system, such as by [`AssetLoader`], [`Process`], and [`AssetSaver`]

[`AssetSaver`]: crate::saver::AssetSaver



