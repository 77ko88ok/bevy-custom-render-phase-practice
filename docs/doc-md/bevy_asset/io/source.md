**bevy_asset > io > source**

# Module: io::source

## Contents

**Structs**

- [`AssetSource`](#assetsource) - A collection of unprocessed and processed [`AssetReader`](crate::io::AssetReader), [`AssetWriter`](crate::io::AssetWriter), and [`AssetWatcher`] instances
- [`AssetSourceBuilder`](#assetsourcebuilder) - Metadata about an "asset source", such as how to construct the [`AssetReader`](crate::io::AssetReader) and [`AssetWriter`](crate::io::AssetWriter) for the source,
- [`AssetSourceBuilders`](#assetsourcebuilders) - A [`Resource`] that hold (repeatable) functions capable of producing new [`AssetReader`](crate::io::AssetReader) and [`AssetWriter`](crate::io::AssetWriter) instances
- [`AssetSources`](#assetsources) - A collection of [`AssetSource`]s.
- [`MissingAssetSourceError`](#missingassetsourceerror) - An error returned when an [`AssetSource`] does not exist for a given id.
- [`MissingAssetWriterError`](#missingassetwritererror) - An error returned when an [`AssetWriter`](crate::io::AssetWriter) does not exist for a given id.
- [`MissingProcessedAssetReaderError`](#missingprocessedassetreadererror) - An error returned when a processed [`AssetReader`](crate::io::AssetReader) does not exist for a given id.
- [`MissingProcessedAssetWriterError`](#missingprocessedassetwritererror) - An error returned when a processed [`AssetWriter`](crate::io::AssetWriter) does not exist for a given id.

**Enums**

- [`AssetSourceId`](#assetsourceid) - A reference to an "asset source", which maps to an [`AssetReader`](crate::io::AssetReader) and/or [`AssetWriter`](crate::io::AssetWriter).

---

## bevy_asset::io::source::AssetSource

*Struct*

A collection of unprocessed and processed [`AssetReader`](crate::io::AssetReader), [`AssetWriter`](crate::io::AssetWriter), and [`AssetWatcher`] instances
for a specific asset source, identified by an [`AssetSourceId`].

**Methods:**

- `fn id(self: &Self) -> AssetSourceId<'static>` - Returns this source's id.
- `fn reader(self: &Self) -> &dyn ErasedAssetReader` - Return's this source's unprocessed [`AssetReader`](crate::io::AssetReader).
- `fn writer(self: &Self) -> Result<&dyn ErasedAssetWriter, MissingAssetWriterError>` - Return's this source's unprocessed [`AssetWriter`](crate::io::AssetWriter), if it exists.
- `fn processed_reader(self: &Self) -> Result<&dyn ErasedAssetReader, MissingProcessedAssetReaderError>` - Return's this source's processed [`AssetReader`](crate::io::AssetReader), if it exists.
- `fn processed_writer(self: &Self) -> Result<&dyn ErasedAssetWriter, MissingProcessedAssetWriterError>` - Return's this source's processed [`AssetWriter`](crate::io::AssetWriter), if it exists.
- `fn event_receiver(self: &Self) -> Option<&async_channel::Receiver<AssetSourceEvent>>` - Return's this source's unprocessed event receiver, if the source is currently watching for changes.
- `fn processed_event_receiver(self: &Self) -> Option<&async_channel::Receiver<AssetSourceEvent>>` - Return's this source's processed event receiver, if the source is currently watching for changes.
- `fn should_process(self: &Self) -> bool` - Returns true if the assets in this source should be processed.
- `fn get_default_reader(_path: String) -> impl Trait` - Returns a builder function for this platform's default [`AssetReader`](crate::io::AssetReader). `path` is the relative path to
- `fn get_default_writer(_path: String) -> impl Trait` - Returns a builder function for this platform's default [`AssetWriter`](crate::io::AssetWriter). `path` is the relative path to
- `fn get_default_watch_warning() -> &'static str` - Returns the default non-existent [`AssetWatcher`] warning for the current platform.
- `fn get_default_watcher(path: String, file_debounce_wait_time: Duration) -> impl Trait` - Returns a builder function for this platform's default [`AssetWatcher`]. `path` is the relative path to



## bevy_asset::io::source::AssetSourceBuilder

*Struct*

Metadata about an "asset source", such as how to construct the [`AssetReader`](crate::io::AssetReader) and [`AssetWriter`](crate::io::AssetWriter) for the source,
and whether or not the source is processed.

**Fields:**
- `reader: alloc::boxed::Box<dyn FnMut>` - The [`ErasedAssetReader`] to use on the unprocessed asset.
- `writer: Option<alloc::boxed::Box<dyn FnMut>>` - The [`ErasedAssetWriter`] to use on the unprocessed asset.
- `watcher: Option<alloc::boxed::Box<dyn FnMut>>` - The [`AssetWatcher`] to use for unprocessed assets, if any.
- `processed_reader: Option<alloc::boxed::Box<dyn FnMut>>` - The [`ErasedAssetReader`] to use for processed assets.
- `processed_writer: Option<alloc::boxed::Box<dyn FnMut>>` - The [`ErasedAssetWriter`] to use for processed assets.
- `processed_watcher: Option<alloc::boxed::Box<dyn FnMut>>` - The [`AssetWatcher`] to use for processed assets, if any.
- `watch_warning: Option<&'static str>` - The warning message to display when watching an unprocessed asset fails.
- `processed_watch_warning: Option<&'static str>` - The warning message to display when watching a processed asset fails.

**Methods:**

- `fn new<impl FnMut() -> Box<dyn ErasedAssetReader> + Send + Sync + 'static>(reader: impl Trait) -> AssetSourceBuilder` - Creates a new builder, starting with the provided reader.
- `fn build(self: & mut Self, id: AssetSourceId<'static>, watch: bool, watch_processed: bool) -> AssetSource` - Builds a new [`AssetSource`] with the given `id`. If `watch` is true, the unprocessed source will watch for changes.
- `fn with_reader<impl FnMut() -> Box<dyn ErasedAssetReader> + Send + Sync + 'static>(self: Self, reader: impl Trait) -> Self` - Will use the given `reader` function to construct unprocessed [`AssetReader`](crate::io::AssetReader) instances.
- `fn with_writer<impl FnMut(bool) -> Option<Box<dyn ErasedAssetWriter>> + Send + Sync + 'static>(self: Self, writer: impl Trait) -> Self` - Will use the given `writer` function to construct unprocessed [`AssetWriter`](crate::io::AssetWriter) instances.
- `fn with_watcher<impl FnMut(async_channel::Sender<AssetSourceEvent>) -> Option<Box<dyn AssetWatcher>> + Send + Sync + 'static>(self: Self, watcher: impl Trait) -> Self` - Will use the given `watcher` function to construct unprocessed [`AssetWatcher`] instances.
- `fn with_processed_reader<impl FnMut() -> Box<dyn ErasedAssetReader> + Send + Sync + 'static>(self: Self, reader: impl Trait) -> Self` - Will use the given `reader` function to construct processed [`AssetReader`](crate::io::AssetReader) instances.
- `fn with_processed_writer<impl FnMut(bool) -> Option<Box<dyn ErasedAssetWriter>> + Send + Sync + 'static>(self: Self, writer: impl Trait) -> Self` - Will use the given `writer` function to construct processed [`AssetWriter`](crate::io::AssetWriter) instances.
- `fn with_processed_watcher<impl FnMut(async_channel::Sender<AssetSourceEvent>) -> Option<Box<dyn AssetWatcher>> + Send + Sync + 'static>(self: Self, watcher: impl Trait) -> Self` - Will use the given `watcher` function to construct processed [`AssetWatcher`] instances.
- `fn with_watch_warning(self: Self, warning: &'static str) -> Self` - Enables a warning for the unprocessed source watcher, which will print when watching is enabled and the unprocessed source doesn't have a watcher.
- `fn with_processed_watch_warning(self: Self, warning: &'static str) -> Self` - Enables a warning for the processed source watcher, which will print when watching is enabled and the processed source doesn't have a watcher.
- `fn platform_default(path: &str, processed_path: Option<&str>) -> Self` - Returns a builder containing the "platform default source" for the given `path` and `processed_path`.



## bevy_asset::io::source::AssetSourceBuilders

*Struct*

A [`Resource`] that hold (repeatable) functions capable of producing new [`AssetReader`](crate::io::AssetReader) and [`AssetWriter`](crate::io::AssetWriter) instances
for a given asset source.

**Methods:**

- `fn insert<impl Into<AssetSourceId<'static>>>(self: & mut Self, id: impl Trait, source: AssetSourceBuilder)` - Inserts a new builder with the given `id`
- `fn get_mut<'a, 'b, impl Into<AssetSourceId<'b>>>(self: &'a  mut Self, id: impl Trait) -> Option<&'a  mut AssetSourceBuilder>` - Gets a mutable builder with the given `id`, if it exists.
- `fn build_sources(self: & mut Self, watch: bool, watch_processed: bool) -> AssetSources` - Builds a new [`AssetSources`] collection. If `watch` is true, the unprocessed sources will watch for changes.
- `fn init_default_source(self: & mut Self, path: &str, processed_path: Option<&str>)` - Initializes the default [`AssetSourceBuilder`] if it has not already been set.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_asset::io::source::AssetSourceId

*Enum*

A reference to an "asset source", which maps to an [`AssetReader`](crate::io::AssetReader) and/or [`AssetWriter`](crate::io::AssetWriter).

* [`AssetSourceId::Default`] corresponds to "default asset paths" that don't specify a source: `/path/to/asset.png`
* [`AssetSourceId::Name`] corresponds to asset paths that _do_ specify a source: `remote://path/to/asset.png`, where `remote` is the name.

**Generic Parameters:**
- 'a

**Variants:**
- `Default` - The default asset source.
- `Name(atomicow::CowArc<'a, str>)` - A non-default named asset source.

**Methods:**

- `fn new<impl Into<CowArc<'a, str>>>(source: Option<impl Trait>) -> AssetSourceId<'a>` - Creates a new [`AssetSourceId`]
- `fn as_str(self: &Self) -> Option<&str>` - Returns [`None`] if this is [`AssetSourceId::Default`] and [`Some`] containing the
- `fn into_owned(self: Self) -> AssetSourceId<'static>` - If this is not already an owned / static id, create one. Otherwise, it will return itself (with a static lifetime).
- `fn clone_owned(self: &Self) -> AssetSourceId<'static>` - Clones into an owned [`AssetSourceId<'static>`].

**Traits:** Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **From**
  - `fn from(value: Option<&'static str>) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(value: &'static str) -> Self`
- **From**
  - `fn from(value: String) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: &'a AssetSourceId<'b>) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_asset::io::source::AssetSources

*Struct*

A collection of [`AssetSource`]s.

**Methods:**

- `fn get<'a, 'b, impl Into<AssetSourceId<'b>>>(self: &'a Self, id: impl Trait) -> Result<&'a AssetSource, MissingAssetSourceError>` - Gets the [`AssetSource`] with the given `id`, if it exists.
- `fn iter(self: &Self) -> impl Trait` - Iterates all asset sources in the collection (including the default source).
- `fn iter_mut(self: & mut Self) -> impl Trait` - Mutably iterates all asset sources in the collection (including the default source).
- `fn iter_processed(self: &Self) -> impl Trait` - Iterates all processed asset sources in the collection (including the default source).
- `fn iter_processed_mut(self: & mut Self) -> impl Trait` - Mutably iterates all processed asset sources in the collection (including the default source).
- `fn ids(self: &Self) -> impl Trait` - Iterates over the [`AssetSourceId`] of every [`AssetSource`] in the collection (including the default source).



## bevy_asset::io::source::MissingAssetSourceError

*Struct*

An error returned when an [`AssetSource`] does not exist for a given id.

**Tuple Struct**: `()`

**Traits:** Error, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_asset::io::source::MissingAssetWriterError

*Struct*

An error returned when an [`AssetWriter`](crate::io::AssetWriter) does not exist for a given id.

**Tuple Struct**: `()`

**Traits:** Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_asset::io::source::MissingProcessedAssetReaderError

*Struct*

An error returned when a processed [`AssetReader`](crate::io::AssetReader) does not exist for a given id.

**Tuple Struct**: `()`

**Traits:** Error, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_asset::io::source::MissingProcessedAssetWriterError

*Struct*

An error returned when a processed [`AssetWriter`](crate::io::AssetWriter) does not exist for a given id.

**Tuple Struct**: `()`

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



