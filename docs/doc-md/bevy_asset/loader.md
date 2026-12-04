**bevy_asset > loader**

# Module: loader

## Contents

**Structs**

- [`ErasedLoadedAsset`](#erasedloadedasset) - A "type erased / boxed" counterpart to [`LoadedAsset`]. This is used in places where the loaded type is not statically known.
- [`LoadContext`](#loadcontext) - A context that provides access to assets in [`AssetLoader`]s, tracks dependencies, and collects asset load state.
- [`LoadedAsset`](#loadedasset) - The successful result of an [`AssetLoader::load`] call. This contains the loaded "root" asset and any other "labeled" assets produced

**Enums**

- [`DeserializeMetaError`](#deserializemetaerror) - An error that occurs while deserializing [`AssetMeta`].
- [`LoadDirectError`](#loaddirecterror) - An error that occurs when attempting an async load using [`NestedLoadBuilder`].
- [`ReadAssetBytesError`](#readassetbyteserror) - An error produced when calling [`LoadContext::read_asset_bytes`]

**Traits**

- [`AssetLoader`](#assetloader) - Loads an [`Asset`] from a given byte [`Reader`]. This can accept [`AssetLoader::Settings`], which configure how the [`Asset`]
- [`ErasedAssetLoader`](#erasedassetloader) - Provides type-erased access to an [`AssetLoader`].

---

## bevy_asset::loader::AssetLoader

*Trait*

Loads an [`Asset`] from a given byte [`Reader`]. This can accept [`AssetLoader::Settings`], which configure how the [`Asset`]
should be loaded.

This trait is generally used in concert with [`AssetReader`](crate::io::AssetReader) to load assets from a byte source.

For a complementary version of this trait that can save assets, see [`AssetSaver`](crate::saver::AssetSaver).

**Methods:**

- `Asset`: The top level [`Asset`] loaded by this [`AssetLoader`].
- `Settings`: The settings type used by this [`AssetLoader`].
- `Error`: The type of [error](`std::error::Error`) which could be encountered by this loader.
- `load`: Asynchronously loads [`AssetLoader::Asset`] (and any other labeled assets) from the bytes provided by [`Reader`].
- `extensions`: Returns a list of extensions supported by this [`AssetLoader`], without the preceding dot.



## bevy_asset::loader::DeserializeMetaError

*Enum*

An error that occurs while deserializing [`AssetMeta`].

**Variants:**
- `DeserializeSettings(ron::error::SpannedError)` - Failed to deserialize the asset metadata.
- `DeserializeMinimal(ron::error::SpannedError)` - Failed to deserialize the minimal asset metadata.

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(source: SpannedError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_asset::loader::ErasedAssetLoader

*Trait*

Provides type-erased access to an [`AssetLoader`].

**Methods:**

- `load`: Asynchronously loads the asset(s) from the bytes provided by [`Reader`].
- `extensions`: Returns a list of extensions supported by this asset loader, without the preceding dot.
- `deserialize_meta`: Deserializes metadata from the input `meta` bytes into the appropriate type (erased as [`Box<dyn AssetMetaDyn>`]).
- `default_meta`: Returns the default meta value for the [`AssetLoader`] (erased as [`Box<dyn AssetMetaDyn>`]).
- `type_path`: Returns the type path of the [`AssetLoader`].
- `type_id`: Returns the [`TypeId`] of the [`AssetLoader`].
- `asset_type_name`: Returns the type name of the top-level [`Asset`] loaded by the [`AssetLoader`].
- `asset_type_id`: Returns the [`TypeId`] of the top-level [`Asset`] loaded by the [`AssetLoader`].



## bevy_asset::loader::ErasedLoadedAsset

*Struct*

A "type erased / boxed" counterpart to [`LoadedAsset`]. This is used in places where the loaded type is not statically known.

**Methods:**

- `fn take<A>(self: Self) -> Option<A>` - Cast (and take ownership) of the [`Asset`] value of the given type. This will return [`Some`] if
- `fn get<A>(self: &Self) -> Option<&A>` - Retrieves a reference to the internal [`Asset`] type, if it matches the type `A`. Otherwise returns [`None`].
- `fn asset_type_id(self: &Self) -> TypeId` - Retrieves the [`TypeId`] of the stored [`Asset`] type.
- `fn asset_type_name(self: &Self) -> &'static str` - Retrieves the `type_name` of the stored [`Asset`] type.
- `fn get_labeled<impl AsRef<str>>(self: &Self, label: impl Trait) -> Option<&ErasedLoadedAsset>` - Returns the [`ErasedLoadedAsset`] for the given label, if it exists.
- `fn get_labeled_by_id<impl Into<UntypedAssetId>>(self: &Self, id: impl Trait) -> Option<&ErasedLoadedAsset>` - Returns the labeled asset given its asset ID if it exists.
- `fn iter_labels(self: &Self) -> impl Trait` - Iterate over all labels for "labeled assets" in the loaded asset
- `fn downcast<A>(self: Self) -> Result<LoadedAsset<A>, ErasedLoadedAsset>` - Cast this loaded asset as the given type. If the type does not match,

**Trait Implementations:**

- **From**
  - `fn from(asset: LoadedAsset<A>) -> Self`



## bevy_asset::loader::LoadContext

*Struct*

A context that provides access to assets in [`AssetLoader`]s, tracks dependencies, and collects asset load state.

Any asset state accessed by [`LoadContext`] will be tracked and stored for use in dependency events and asset preprocessing.

**Generic Parameters:**
- 'a

**Methods:**

- `fn begin_labeled_asset(self: &Self) -> LoadContext` - Begins a new labeled asset load. Use the returned [`LoadContext`] to load
- `fn labeled_asset_scope<A, E, impl Into<CowArc<'static, str>>, impl FnOnce(&mut LoadContext) -> Result<A, E>>(self: & mut Self, label: impl Trait, load: impl Trait) -> Result<Handle<A>, E>` - Creates a new [`LoadContext`] for the given `label`. The `load` function is responsible for loading an [`Asset`] of
- `fn add_labeled_asset<A, impl Into<CowArc<'static, str>>>(self: & mut Self, label: impl Trait, asset: A) -> Handle<A>` - This will add the given `asset` as a "labeled [`Asset`]" with the `label` label.
- `fn add_loaded_labeled_asset<A, impl Into<CowArc<'static, str>>>(self: & mut Self, label: impl Trait, loaded_asset: LoadedAsset<A>) -> Handle<A>` - Add a [`LoadedAsset`] that is a "labeled sub asset" of the root path of this load context.
- `fn has_labeled_asset<'b, impl Into<CowArc<'b, str>>>(self: &Self, label: impl Trait) -> bool` - Returns `true` if an asset with the label `label` exists in this context.
- `fn finish<A>(self: Self, value: A) -> LoadedAsset<A>` - "Finishes" this context by populating the final [`Asset`] value.
- `fn path(self: &Self) -> &AssetPath<'static>` - Gets the source asset path for this load context.
- `fn read_asset_bytes<'b, 'c, impl Into<AssetPath<'c>>>(self: &'b  mut Self, path: impl Trait) -> Result<Vec<u8>, ReadAssetBytesError>` - Reads the asset at the given path and returns its bytes
- `fn get_label_handle<'b, A, impl Into<CowArc<'b, str>>>(self: & mut Self, label: impl Trait) -> Handle<A>` - Returns a handle to an asset of type `A` with the label `label`. This [`LoadContext`] must produce an asset of the
- `fn get_labeled<impl AsRef<str>>(self: &Self, label: impl Trait) -> Option<&ErasedLoadedAsset>` - Returns the labeled asset if it exists.
- `fn get_labeled_by_id<impl Into<UntypedAssetId>>(self: &Self, id: impl Trait) -> Option<&ErasedLoadedAsset>` - Returns the labeled asset given its asset ID if it exists.
- `fn load_builder(self: & mut Self) -> NestedLoadBuilder<'a>` - Create a builder for loading nested assets in this context.
- `fn load<'b, A, impl Into<AssetPath<'b>>>(self: & mut Self, path: impl Trait) -> Handle<A>` - Retrieves a handle for the asset at the given path and adds that path as a dependency of the asset.

**Trait Implementations:**

- **LoadFromPath**
  - `fn load_from_path_erased(self: & mut Self, type_id: TypeId, path: AssetPath<'static>) -> UntypedHandle`



## bevy_asset::loader::LoadDirectError

*Enum*

An error that occurs when attempting an async load using [`NestedLoadBuilder`].

**Variants:**
- `EmptyPath(crate::path::AssetPath<'static>)` - The asset path was empty.
- `RequestedSubasset(crate::path::AssetPath<'static>)` - Loading an asset path with a subasset at the end is unsupported. See issue [#18291].
- `LoadError{ dependency: crate::path::AssetPath<'static>, error: alloc::boxed::Box<crate::AssetLoadError> }` - A general [`AssetLoadError`] for an asset dependency.

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_asset::loader::LoadedAsset

*Struct*

The successful result of an [`AssetLoader::load`] call. This contains the loaded "root" asset and any other "labeled" assets produced
by the loader. It also holds the input [`AssetMeta`] (if it exists) and tracks dependencies:
* normal dependencies: dependencies that must be loaded as part of this asset load (ex: assets a given asset has handles to).
* Loader dependencies: dependencies whose actual asset values are used during the load process

**Generic Parameters:**
- A

**Methods:**

- `fn new_with_dependencies(value: A) -> Self` - Create a new loaded asset. This will use [`VisitAssetDependencies`](crate::VisitAssetDependencies) to populate `dependencies`.
- `fn take(self: Self) -> A` - Cast (and take ownership) of the [`Asset`] value of the given type.
- `fn get(self: &Self) -> &A` - Retrieves a reference to the internal [`Asset`] type.
- `fn get_labeled<impl AsRef<str>>(self: &Self, label: impl Trait) -> Option<&ErasedLoadedAsset>` - Returns the [`ErasedLoadedAsset`] for the given label, if it exists.
- `fn get_labeled_by_id<impl Into<UntypedAssetId>>(self: &Self, id: impl Trait) -> Option<&ErasedLoadedAsset>` - Returns the labeled asset given its asset ID if it exists.
- `fn iter_labels(self: &Self) -> impl Trait` - Iterate over all labels for "labeled assets" in the loaded asset

**Trait Implementations:**

- **From**
  - `fn from(asset: A) -> Self`



## bevy_asset::loader::ReadAssetBytesError

*Enum*

An error produced when calling [`LoadContext::read_asset_bytes`]

**Variants:**
- `EmptyPath(crate::path::AssetPath<'static>)`
- `DeserializeMetaError(DeserializeMetaError)`
- `AssetReaderError(crate::AssetReaderError)`
- `MissingAssetSourceError(crate::MissingAssetSourceError)`
- `MissingProcessedAssetReaderError(crate::MissingProcessedAssetReaderError)`
- `Io{ path: std::path::PathBuf, source: std::io::Error }` - Encountered an I/O error while loading an asset.
- `MissingAssetHash`

**Trait Implementations:**

- **From**
  - `fn from(source: MissingAssetSourceError) -> Self`
- **From**
  - `fn from(source: DeserializeMetaError) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: MissingProcessedAssetReaderError) -> Self`
- **From**
  - `fn from(source: AssetReaderError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`



