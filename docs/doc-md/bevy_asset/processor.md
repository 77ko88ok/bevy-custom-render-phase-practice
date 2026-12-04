**bevy_asset > processor**

# Module: processor

## Contents

**Structs**

- [`AssetProcessor`](#assetprocessor) - A "background" asset processor that reads asset values from a source [`AssetSource`] (which corresponds to an [`AssetReader`](crate::io::AssetReader) / [`AssetWriter`](crate::io::AssetWriter) pair),
- [`AssetProcessorData`](#assetprocessordata) - Internal data stored inside an [`AssetProcessor`].
- [`ProcessorAssetInfos`](#processorassetinfos) - The "current" in memory view of the asset space. This is "eventually consistent". It does not directly

**Enums**

- [`GetProcessorError`](#getprocessorerror) - An error when retrieving an asset processor.
- [`InitializeError`](#initializeerror) - An error that occurs when initializing the [`AssetProcessor`].
- [`ProcessResult`](#processresult) - The (successful) result of processing an asset
- [`ProcessStatus`](#processstatus) - The final status of processing an asset
- [`ProcessorState`](#processorstate) - The current state of the [`AssetProcessor`].
- [`SetTransactionLogFactoryError`](#settransactionlogfactoryerror) - An error when attempting to set the transaction log factory.

---

## bevy_asset::processor::AssetProcessor

*Struct*

A "background" asset processor that reads asset values from a source [`AssetSource`] (which corresponds to an [`AssetReader`](crate::io::AssetReader) / [`AssetWriter`](crate::io::AssetWriter) pair),
processes them in some way, and writes them to a destination [`AssetSource`].

This will create .meta files (a human-editable serialized form of [`AssetMeta`]) in the source [`AssetSource`] for assets
that can be loaded and/or processed. This enables developers to configure how each asset should be loaded and/or processed.

[`AssetProcessor`] can be run in the background while a Bevy App is running. Changes to assets will be automatically detected and hot-reloaded.

Assets will only be re-processed if they have been changed. A hash of each asset source is stored in the metadata of the processed version of the
asset, which is used to determine if the asset source has actually changed.

A [`ProcessorTransactionLog`] is produced, which uses "write-ahead logging" to make the [`AssetProcessor`] crash and failure resistant. If a failed/unfinished
transaction from a previous run is detected, the affected asset(s) will be re-processed.

[`AssetProcessor`] can be cloned. It is backed by an [`Arc`] so clones will share state. Clones can be freely used in parallel.

**Methods:**

- `fn new(sources: & mut AssetSourceBuilders, watch_processed: bool) -> (Self, Arc<AssetSources>)` - Creates a new [`AssetProcessor`] instance.
- `fn data(self: &Self) -> &Arc<AssetProcessorData>` - Gets a reference to the [`Arc`] containing the [`AssetProcessorData`].
- `fn server(self: &Self) -> &AssetServer` - The "internal" [`AssetServer`] used by the [`AssetProcessor`]. This is _separate_ from the asset processor used by
- `fn get_state(self: &Self) -> ProcessorState` - Retrieves the current [`ProcessorState`]
- `fn get_source<'a, impl Into<AssetSourceId<'a>>>(self: &Self, id: impl Trait) -> Result<&AssetSource, MissingAssetSourceError>` - Retrieves the [`AssetSource`] for this processor
- `fn sources(self: &Self) -> &AssetSources` - Retrieves all the [`AssetSource`]s for this processor.
- `fn start(processor: Res<Self>)` - Starts the processor in a background thread.
- `fn write_default_meta_file_for_path<impl Into<AssetPath<'_>>>(self: &Self, path: impl Trait) -> Result<(), WriteDefaultMetaError>` - Writes the default meta file for the provided `path`.
- `fn register_processor<P>(self: &Self, processor: P)` - Register a new asset processor.
- `fn set_default_processor<P>(self: &Self, extension: &str)` - Set the default processor for the given `extension`. Make sure `P` is registered with [`AssetProcessor::register_processor`].
- `fn get_default_processor(self: &Self, extension: &str) -> Option<Arc<dyn ErasedProcessor>>` - Returns the default processor for the given `extension`, if it exists.
- `fn get_processor(self: &Self, processor_type_name: &str) -> Result<Arc<dyn ErasedProcessor>, GetProcessorError>` - Returns the processor with the given `processor_type_name`, if it exists.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_asset::processor::AssetProcessorData

*Struct*

Internal data stored inside an [`AssetProcessor`].

**Methods:**

- `fn set_log_factory(self: &Self, factory: Box<dyn ProcessorTransactionLogFactory>) -> Result<(), SetTransactionLogFactoryError>` - Sets the transaction log factory for the processor.
- `fn wait_until_processed(self: &Self, path: AssetPath<'static>) -> ProcessStatus` - Returns a future that will not finish until the path has been processed.
- `fn wait_until_initialized(self: &Self)` - Returns a future that will not finish until the processor has been initialized.
- `fn wait_until_finished(self: &Self)` - Returns a future that will not finish until processing has finished.



## bevy_asset::processor::GetProcessorError

*Enum*

An error when retrieving an asset processor.

**Variants:**
- `Missing(alloc::string::String)` - The processor of that name does not exist.
- `Ambiguous{ processor_short_name: alloc::string::String, ambiguous_processor_names: alloc::vec::Vec<&'static str> }` - The given short name is ambiguous between several processors.

**Traits:** Eq, Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_asset::processor::InitializeError

*Enum*

An error that occurs when initializing the [`AssetProcessor`].

**Variants:**
- `FailedToReadSourcePaths(crate::AssetReaderError)`
- `FailedToReadDestinationPaths(crate::AssetReaderError)`
- `ValidateLogError(ValidateLogError)`

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: ValidateLogError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`



## bevy_asset::processor::ProcessResult

*Enum*

The (successful) result of processing an asset

**Variants:**
- `Processed(crate::ProcessedInfo)`
- `SkippedNotChanged`
- `Ignored`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_asset::processor::ProcessStatus

*Enum*

The final status of processing an asset

**Variants:**
- `Processed`
- `Failed`
- `NonExistent`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_asset::processor::ProcessorAssetInfos

*Struct*

The "current" in memory view of the asset space. This is "eventually consistent". It does not directly
represent the state of assets in storage, but rather a valid historical view that will gradually become more
consistent as events are processed.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_asset::processor::ProcessorState

*Enum*

The current state of the [`AssetProcessor`].

**Variants:**
- `Initializing` - The processor is still initializing, which involves scanning the current asset folders,
- `Processing` - The processor is currently processing assets.
- `Finished` - The processor has finished processing all valid assets and reporting invalid assets.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_asset::processor::SetTransactionLogFactoryError

*Enum*

An error when attempting to set the transaction log factory.

**Variants:**
- `AlreadyInUse` - The transaction log is already in use, so setting the factory does nothing.

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



