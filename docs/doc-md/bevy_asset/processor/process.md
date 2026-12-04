**bevy_asset > processor > process**

# Module: processor::process

## Contents

**Structs**

- [`LoadTransformAndSave`](#loadtransformandsave) - A flexible [`Process`] implementation that loads the source [`Asset`] using the `L` [`AssetLoader`], then transforms
- [`LoadTransformAndSaveSettings`](#loadtransformandsavesettings) - Settings for the [`LoadTransformAndSave`] [`Process::Settings`] implementation.
- [`ProcessContext`](#processcontext) - Provides scoped data access to the [`AssetProcessor`].

**Enums**

- [`MetaTypePathKind`](#metatypepathkind) - Specifies which kind of path to use to specify a type.
- [`ProcessError`](#processerror) - An error that is encountered during [`Process::process`].

**Traits**

- [`ErasedProcessor`](#erasedprocessor) - A type-erased variant of [`Process`] that enables interacting with processor implementations without knowing
- [`Process`](#process) - Asset "processor" logic that reads input asset bytes (stored on [`ProcessContext`]), processes the value in some way,

---

## bevy_asset::processor::process::ErasedProcessor

*Trait*

A type-erased variant of [`Process`] that enables interacting with processor implementations without knowing
their type.

**Methods:**

- `process`: Type-erased variant of [`Process::process`].
- `deserialize_meta`: Deserialized `meta` as type-erased [`AssetMeta`], operating under the assumption that it matches the meta
- `type_path`: Returns the type-path of the original [`Process`].
- `short_type_path`: Returns the short type path of this processor.
- `default_meta`: Returns the default type-erased [`AssetMeta`] for the underlying [`Process`] impl.



## bevy_asset::processor::process::LoadTransformAndSave

*Struct*

A flexible [`Process`] implementation that loads the source [`Asset`] using the `L` [`AssetLoader`], then transforms
the `L` asset into an `S` [`AssetSaver`] asset using the `T` [`AssetTransformer`], and lastly saves the asset using the `S` [`AssetSaver`].

When creating custom processors, it is generally recommended to use the [`LoadTransformAndSave`] [`Process`] implementation,
as it encourages you to separate your code into an [`AssetLoader`] capable of loading assets without processing enabled,
an [`AssetTransformer`] capable of converting from an `L` asset to an `S` asset, and
an [`AssetSaver`] that allows you save any `S` asset. However you can
also implement [`Process`] directly if [`LoadTransformAndSave`] feels limiting or unnecessary.

If your [`Process`] does not need to transform the [`Asset`], you can use [`IdentityAssetTransformer`] as `T`.
This will directly return the input [`Asset`], allowing your [`Process`] to directly load and then save an [`Asset`].
However, this pattern should only be used for cases such as file format conversion.
Otherwise, consider refactoring your [`AssetLoader`] and [`AssetSaver`] to isolate the transformation step into an explicit [`AssetTransformer`].

This uses [`LoadTransformAndSaveSettings`] to configure the processor.

[`Asset`]: crate::Asset

**Generic Parameters:**
- L
- T
- S

**Methods:**

- `fn new(transformer: T, saver: S) -> Self`

**Trait Implementations:**

- **From**
  - `fn from(value: S) -> Self`
- **Process**
  - `fn process(self: &Self, context: & mut ProcessContext, settings: &<Self as >::Settings, writer: & mut Writer) -> Result<<<Self as >::OutputLoader as AssetLoader>::Settings, ProcessError>`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`



## bevy_asset::processor::process::LoadTransformAndSaveSettings

*Struct*

Settings for the [`LoadTransformAndSave`] [`Process::Settings`] implementation.

`LoaderSettings` corresponds to [`AssetLoader::Settings`], `TransformerSettings` corresponds to [`AssetTransformer::Settings`],
and `SaverSettings` corresponds to [`AssetSaver::Settings`].

**Generic Parameters:**
- LoaderSettings
- TransformerSettings
- SaverSettings

**Fields:**
- `loader_settings: LoaderSettings` - The [`AssetLoader::Settings`] for [`LoadTransformAndSave`].
- `transformer_settings: TransformerSettings` - The [`AssetTransformer::Settings`] for [`LoadTransformAndSave`].
- `saver_settings: SaverSettings` - The [`AssetSaver::Settings`] for [`LoadTransformAndSave`].

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Default**
  - `fn default() -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



## bevy_asset::processor::process::MetaTypePathKind

*Enum*

Specifies which kind of path to use to specify a type.

**Variants:**
- `Short` - Use the short type path.
- `Long` - Use the fully-qualified type path.



## bevy_asset::processor::process::Process

*Trait*

Asset "processor" logic that reads input asset bytes (stored on [`ProcessContext`]), processes the value in some way,
and then writes the final processed bytes with [`Writer`]. The resulting bytes must be loadable with the given [`Process::OutputLoader`].

This is a "low level", maximally flexible interface. Most use cases are better served by the [`LoadTransformAndSave`] implementation
of [`Process`].

**Methods:**

- `Settings`: The configuration / settings used to process the asset. This will be stored in the [`AssetMeta`] and is user-configurable per-asset.
- `OutputLoader`: The [`AssetLoader`] that will be used to load the final processed asset.
- `process`: Processes the asset stored on `context` in some way using the settings stored on `meta`. The results are written to `writer`. The



## bevy_asset::processor::process::ProcessContext

*Struct*

Provides scoped data access to the [`AssetProcessor`].
This must only expose processor data that is represented in the asset's hash.

**Generic Parameters:**
- 'a

**Methods:**

- `fn load_source_asset<L>(self: & mut Self, settings: &<L as >::Settings) -> Result<ErasedLoadedAsset, AssetLoadError>` - Load the source asset using the `L` [`AssetLoader`] and the passed in `meta` config.
- `fn path(self: &Self) -> &AssetPath<'static>` - The path of the asset being processed.
- `fn asset_reader(self: & mut Self) -> & mut dyn Reader` - The reader for the asset being processed.



## bevy_asset::processor::process::ProcessError

*Enum*

An error that is encountered during [`Process::process`].

**Variants:**
- `MissingAssetLoaderForExtension(crate::MissingAssetLoaderForExtensionError)`
- `MissingAssetLoaderForTypeName(crate::MissingAssetLoaderForTypeNameError)`
- `MissingProcessor(alloc::String)` - No processor with that name is registered..
- `AmbiguousProcessor{ processor_short_name: alloc::String, ambiguous_processor_names: alloc::vec::Vec<&'static str> }` - The given short name is ambiguous between several processors.
- `AssetReaderError{ path: crate::AssetPath<'static>, err: crate::AssetReaderError }` - Encountered an [`AssetReaderError`] for this path.
- `AssetWriterError{ path: crate::AssetPath<'static>, err: crate::AssetWriterError }` - Encountered an [`AssetWriterError`] for this path.
- `MissingAssetWriterError(crate::MissingAssetWriterError)`
- `MissingProcessedAssetReaderError(crate::MissingProcessedAssetReaderError)`
- `MissingProcessedAssetWriterError(crate::MissingProcessedAssetWriterError)`
- `ReadAssetMetaError{ path: crate::AssetPath<'static>, err: crate::AssetReaderError }` - Encountered an [`AssetReaderError`] when reading the asset metadata for this path.
- `DeserializeMetaError(crate::DeserializeMetaError)`
- `AssetLoadError(crate::AssetLoadError)`
- `WrongMetaType` - The wrong meta type was passed into a processor.
- `AssetSaveError(bevy_ecs::error::BevyError)` - Encountered an error while saving the asset.
- `AssetTransformError(alloc::boxed::Box<dyn core::error::Error>)` - Encountered an error while transforming the asset.
- `ExtensionRequired` - Assets without extensions are not supported.

**Trait Implementations:**

- **From**
  - `fn from(source: MissingAssetLoaderForTypeNameError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(err: GetProcessorError) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: MissingProcessedAssetReaderError) -> Self`
- **From**
  - `fn from(source: DeserializeMetaError) -> Self`
- **From**
  - `fn from(source: MissingAssetWriterError) -> Self`
- **From**
  - `fn from(source: MissingAssetLoaderForExtensionError) -> Self`
- **From**
  - `fn from(source: AssetLoadError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: MissingProcessedAssetWriterError) -> Self`



