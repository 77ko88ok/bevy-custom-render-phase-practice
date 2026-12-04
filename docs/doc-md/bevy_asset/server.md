**bevy_asset > server**

# Module: server

## Contents

**Structs**

- [`AddAsyncError`](#addasyncerror) - An error that occurs while resolving an asset added by `add_async`.
- [`AssetLoaderError`](#assetloadererror) - An error that can occur during asset loading.
- [`AssetServer`](#assetserver) - Loads and tracks the state of [`Asset`] values from a configured [`AssetReader`](crate::io::AssetReader).
- [`LoadBuilder`](#loadbuilder) - A builder for initiating a more complex load than the one provided by [`AssetServer::load`].
- [`MissingAssetLoaderForExtensionError`](#missingassetloaderforextensionerror) - An error that occurs when an [`AssetLoader`] is not registered for a given extension.
- [`MissingAssetLoaderForTypeIdError`](#missingassetloaderfortypeiderror) - An error that occurs when an [`AssetLoader`] is not registered for a given [`Asset`] [`TypeId`].
- [`MissingAssetLoaderForTypeNameError`](#missingassetloaderfortypenameerror) - An error that occurs when an [`AssetLoader`] is not registered for a given [`core::any::type_name`].
- [`RequestedHandleTypeMismatchError`](#requestedhandletypemismatcherror) - An error that occurs when the requested handle type doesn't match the actual loaded asset type.

**Enums**

- [`AssetLoadError`](#assetloaderror) - An error that occurs during an [`Asset`] load.
- [`AssetServerMode`](#assetservermode) - The "asset mode" the server is currently in.
- [`DependencyLoadState`](#dependencyloadstate) - The load state of an asset's dependencies.
- [`LoadState`](#loadstate) - The load state of an asset.
- [`RecursiveDependencyLoadState`](#recursivedependencyloadstate) - The recursive load state of an asset's dependencies.
- [`WaitForAssetError`](#waitforasseterror) - An error when attempting to wait asynchronously for an [`Asset`] to load.
- [`WriteDefaultMetaError`](#writedefaultmetaerror)

**Functions**

- [`handle_internal_asset_events`](#handle_internal_asset_events) - A system that manages internal [`AssetServer`] events, such as finalizing asset loads.
- [`publish_asset_server_diagnostics`](#publish_asset_server_diagnostics) - A system publishing asset server statistics to [`bevy_diagnostic`].

---

## bevy_asset::server::AddAsyncError

*Struct*

An error that occurs while resolving an asset added by `add_async`.

**Traits:** Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_asset::server::AssetLoadError

*Enum*

An error that occurs during an [`Asset`] load.

**Variants:**
- `EmptyPath(crate::path::AssetPath<'static>)`
- `UnapprovedPath(crate::path::AssetPath<'static>)`
- `RequestedHandleTypeMismatch(alloc::boxed::Box<RequestedHandleTypeMismatchError>)`
- `MissingAssetLoader{ asset_type_id: Option<core::TypeId>, asset_path: alloc::String }`
- `MissingAssetLoaderForExtension(MissingAssetLoaderForExtensionError)`
- `MissingAssetLoaderForTypeName(MissingAssetLoaderForTypeNameError)`
- `MissingAssetLoaderForTypeIdError(MissingAssetLoaderForTypeIdError)`
- `AssetReaderError(crate::AssetReaderError)`
- `MissingAssetSourceError(crate::MissingAssetSourceError)`
- `MissingProcessedAssetReaderError(crate::MissingProcessedAssetReaderError)`
- `AssetMetaReadError`
- `DeserializeMeta{ path: crate::path::AssetPath<'static>, error: alloc::boxed::Box<crate::DeserializeMetaError> }`
- `CannotLoadProcessedAsset{ path: crate::path::AssetPath<'static> }`
- `CannotLoadIgnoredAsset{ path: crate::path::AssetPath<'static> }`
- `AssetLoaderPanic{ path: crate::path::AssetPath<'static>, loader_name: &'static str }`
- `AssetLoaderError(AssetLoaderError)`
- `AddAsyncError(AddAsyncError)`
- `MissingLabel{ base_path: crate::path::AssetPath<'static>, label: alloc::String, all_labels: alloc::vec::Vec<alloc::String> }`

**Trait Implementations:**

- **From**
  - `fn from(source: MissingAssetSourceError) -> Self`
- **From**
  - `fn from(source: MissingProcessedAssetReaderError) -> Self`
- **From**
  - `fn from(source: AssetLoaderError) -> Self`
- **From**
  - `fn from(source: AssetReaderError) -> Self`
- **From**
  - `fn from(source: Box<RequestedHandleTypeMismatchError>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: MissingAssetLoaderForTypeNameError) -> Self`
- **From**
  - `fn from(source: AddAsyncError) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: MissingAssetLoaderForTypeIdError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: MissingAssetLoaderForExtensionError) -> Self`



## bevy_asset::server::AssetLoaderError

*Struct*

An error that can occur during asset loading.

**Methods:**

- `fn path(self: &Self) -> &AssetPath<'static>` - The path of the asset that failed to load.
- `fn error(self: &Self) -> &BevyError` - The error the loader reported when attempting to load the asset.

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_asset::server::AssetServer

*Struct*

Loads and tracks the state of [`Asset`] values from a configured [`AssetReader`](crate::io::AssetReader).
This can be used to kick off new asset loads and retrieve their current load states.

The general process to load an asset is:
1. Initialize a new [`Asset`] type with the [`AssetServer`] via [`AssetApp::init_asset`], which
   will internally call [`AssetServer::register_asset`] and set up related ECS [`Assets`]
   storage and systems.
2. Register one or more [`AssetLoader`]s for that asset with [`AssetApp::init_asset_loader`]
3. Add the asset to your asset folder (defaults to `assets`).
4. Call [`AssetServer::load`] with a path to your asset.

[`AssetServer`] can be cloned. It is backed by an [`Arc`] so clones will share state. Clones can be freely used in parallel.

[`AssetApp::init_asset`]: crate::AssetApp::init_asset
[`AssetApp::init_asset_loader`]: crate::AssetApp::init_asset_loader

**Methods:**

- `fn new(sources: Arc<AssetSources>, mode: AssetServerMode, watching_for_changes: bool, unapproved_path_mode: UnapprovedPathMode) -> Self` - Create a new instance of [`AssetServer`]. If `watch_for_changes` is true, the [`AssetReader`](crate::io::AssetReader) storage will watch for changes to
- `fn new_with_meta_check(sources: Arc<AssetSources>, mode: AssetServerMode, meta_check: AssetMetaCheck, watching_for_changes: bool, unapproved_path_mode: UnapprovedPathMode) -> Self` - Create a new instance of [`AssetServer`]. If `watch_for_changes` is true, the [`AssetReader`](crate::io::AssetReader) storage will watch for changes to
- `fn get_source<'a, impl Into<AssetSourceId<'a>>>(self: &Self, source: impl Trait) -> Result<&AssetSource, MissingAssetSourceError>` - Retrieves the [`AssetSource`] for the given `source`.
- `fn watching_for_changes(self: &Self) -> bool` - Returns true if the [`AssetServer`] watches for changes.
- `fn register_loader<L>(self: &Self, loader: L)` - Registers a new [`AssetLoader`]. [`AssetLoader`]s must be registered before they can be used.
- `fn register_asset<A>(self: &Self, assets: &Assets<A>)` - Registers a new [`Asset`] type. [`Asset`] types must be registered before assets of that type can be loaded.
- `fn get_asset_loader_with_extension(self: &Self, extension: &str) -> Result<Arc<dyn ErasedAssetLoader>, MissingAssetLoaderForExtensionError>` - Returns the registered [`AssetLoader`] associated with the given extension, if it exists.
- `fn get_asset_loader_with_type_name(self: &Self, type_name: &str) -> Result<Arc<dyn ErasedAssetLoader>, MissingAssetLoaderForTypeNameError>` - Returns the registered [`AssetLoader`] associated with the given type name, if it exists.
- `fn get_path_asset_loader<'a, impl Into<AssetPath<'a>>>(self: &Self, path: impl Trait) -> Result<Arc<dyn ErasedAssetLoader>, MissingAssetLoaderForExtensionError>` - Retrieves the default [`AssetLoader`] for the given path, if one can be found.
- `fn get_asset_loader_with_asset_type_id(self: &Self, type_id: TypeId) -> Result<Arc<dyn ErasedAssetLoader>, MissingAssetLoaderForTypeIdError>` - Retrieves the default [`AssetLoader`] for the given [`Asset`] [`TypeId`], if one can be found.
- `fn get_asset_loader_with_asset_type<A>(self: &Self) -> Result<Arc<dyn ErasedAssetLoader>, MissingAssetLoaderForTypeIdError>` - Retrieves the default [`AssetLoader`] for the given [`Asset`] type, if one can be found.
- `fn load<'a, A, impl Into<AssetPath<'a>>>(self: &Self, path: impl Trait) -> Handle<A>` - Begins loading an [`Asset`] of type `A` stored at `path`. This will not block on the asset load. Instead,
- `fn load_builder(self: &Self) -> LoadBuilder` - Returns a [`LoadBuilder`] that can be used to start more complex loads. See [`LoadBuilder`]
- `fn reload<'a, impl Into<AssetPath<'a>>>(self: &Self, path: impl Trait)` - Kicks off a reload of the asset stored at the given path. This will only reload the asset if it currently loaded.
- `fn add<A>(self: &Self, asset: A) -> Handle<A>` - Queues a new asset to be tracked by the [`AssetServer`] and returns a [`Handle`] to it. This can be used to track
- `fn add_async<A, E, impl Future<Output = Result<A, E>> + Send + 'static>(self: &Self, future: impl Trait) -> Handle<A>` - Queues a new asset to be tracked by the [`AssetServer`] and returns a [`Handle`] to it. This can be used to track
- `fn load_folder<'a, impl Into<AssetPath<'a>>>(self: &Self, path: impl Trait) -> Handle<LoadedFolder>` - Loads all assets from the specified folder recursively. The [`LoadedFolder`] asset (when it loads) will
- `fn get_load_states<impl Into<UntypedAssetId>>(self: &Self, id: impl Trait) -> Option<(LoadState, DependencyLoadState, RecursiveDependencyLoadState)>` - Retrieves all loads states for the given asset id.
- `fn get_load_state<impl Into<UntypedAssetId>>(self: &Self, id: impl Trait) -> Option<LoadState>` - Retrieves the main [`LoadState`] of a given asset `id`.
- `fn get_dependency_load_state<impl Into<UntypedAssetId>>(self: &Self, id: impl Trait) -> Option<DependencyLoadState>` - Retrieves the [`DependencyLoadState`] of a given asset `id`'s dependencies.
- `fn get_recursive_dependency_load_state<impl Into<UntypedAssetId>>(self: &Self, id: impl Trait) -> Option<RecursiveDependencyLoadState>` - Retrieves the main [`RecursiveDependencyLoadState`] of a given asset `id`'s recursive dependencies.
- `fn load_state<impl Into<UntypedAssetId>>(self: &Self, id: impl Trait) -> LoadState` - Retrieves the main [`LoadState`] of a given asset `id`.
- `fn dependency_load_state<impl Into<UntypedAssetId>>(self: &Self, id: impl Trait) -> DependencyLoadState` - Retrieves the [`DependencyLoadState`] of a given asset `id`.
- `fn recursive_dependency_load_state<impl Into<UntypedAssetId>>(self: &Self, id: impl Trait) -> RecursiveDependencyLoadState` - Retrieves the  [`RecursiveDependencyLoadState`] of a given asset `id`.
- `fn is_loaded<impl Into<UntypedAssetId>>(self: &Self, id: impl Trait) -> bool` - Convenience method that returns true if the asset has been loaded.
- `fn is_loaded_with_direct_dependencies<impl Into<UntypedAssetId>>(self: &Self, id: impl Trait) -> bool` - Convenience method that returns true if the asset and all of its direct dependencies have been loaded.
- `fn is_loaded_with_dependencies<impl Into<UntypedAssetId>>(self: &Self, id: impl Trait) -> bool` - Convenience method that returns true if the asset, all of its dependencies, and all of its recursive
- `fn are_dependencies_loaded<impl VisitAssetDependencies>(self: &Self, value: &impl Trait) -> bool` - Returns true if all of `value`s dependencies (included recursive dependencies) are loaded.
- `fn are_direct_dependencies_loaded<impl VisitAssetDependencies>(self: &Self, value: &impl Trait) -> bool` - Returns true if all of `value`s dependencies (excluding recursive dependencies) are loaded.
- `fn get_handle<'a, A, impl Into<AssetPath<'a>>>(self: &Self, path: impl Trait) -> Option<Handle<A>>` - Returns an active handle for the given path, if the asset at the given path has already started loading,
- `fn get_id_handle<A>(self: &Self, id: AssetId<A>) -> Option<Handle<A>>` - Get a `Handle` from an `AssetId`.
- `fn get_id_handle_untyped(self: &Self, id: UntypedAssetId) -> Option<UntypedHandle>` - Get an `UntypedHandle` from an `UntypedAssetId`.
- `fn is_managed<impl Into<UntypedAssetId>>(self: &Self, id: impl Trait) -> bool` - Returns `true` if the given `id` corresponds to an asset that is managed by this [`AssetServer`].
- `fn get_path_id<'a, impl Into<AssetPath<'a>>>(self: &Self, path: impl Trait) -> Option<UntypedAssetId>` - Returns an active untyped asset id for the given path, if the asset at the given path has already started loading,
- `fn get_path_ids<'a, impl Into<AssetPath<'a>>>(self: &Self, path: impl Trait) -> Vec<UntypedAssetId>` - Returns all active untyped asset IDs for the given path, if the assets at the given path have already started loading,
- `fn get_handle_untyped<'a, impl Into<AssetPath<'a>>>(self: &Self, path: impl Trait) -> Option<UntypedHandle>` - Returns an active untyped handle for the given path, if the asset at the given path has already started loading,
- `fn get_handles_untyped<'a, impl Into<AssetPath<'a>>>(self: &Self, path: impl Trait) -> Vec<UntypedHandle>` - Returns all active untyped handles for the given path, if the assets at the given path have already started loading,
- `fn get_path_and_type_id_handle(self: &Self, path: &AssetPath, type_id: TypeId) -> Option<UntypedHandle>` - Returns an active untyped handle for the given path and [`TypeId`], if the asset at the given path has already started loading,
- `fn get_path<impl Into<UntypedAssetId>>(self: &Self, id: impl Trait) -> Option<AssetPath>` - Returns the path for the given `id`, if it has one.
- `fn mode(self: &Self) -> AssetServerMode` - Returns the [`AssetServerMode`] this server is currently in.
- `fn preregister_loader<L>(self: &Self, extensions: &[&str])` - Pre-register a loader that will later be added.
- `fn wait_for_asset<A>(self: &Self, handle: &Handle<A>) -> Result<(), WaitForAssetError>` - Returns a future that will suspend until the specified asset and its dependencies finish
- `fn wait_for_asset_untyped(self: &Self, handle: &UntypedHandle) -> Result<(), WaitForAssetError>` - Returns a future that will suspend until the specified asset and its dependencies finish
- `fn wait_for_asset_id<impl Into<UntypedAssetId>>(self: &Self, id: impl Trait) -> Result<(), WaitForAssetError>` - Returns a future that will suspend until the specified asset and its dependencies finish
- `fn write_default_loader_meta_file_for_path<impl Into<AssetPath<'_>>>(self: &Self, path: impl Trait) -> Result<(), WriteDefaultMetaError>` - Writes the default loader meta file for the provided `path`.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **LoadFromPath**
  - `fn load_from_path_erased(self: & mut Self, type_id: TypeId, path: AssetPath<'static>) -> UntypedHandle`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **GetAssetServer**
  - `fn get_asset_server(self: &Self) -> &AssetServer`



## bevy_asset::server::AssetServerMode

*Enum*

The "asset mode" the server is currently in.

**Variants:**
- `Unprocessed` - This server loads unprocessed assets.
- `Processed` - This server loads processed assets.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_asset::server::DependencyLoadState

*Enum*

The load state of an asset's dependencies.

**Variants:**
- `NotLoaded` - The asset has not started loading yet
- `Loading` - Dependencies are still loading
- `Loaded` - Dependencies have all loaded
- `Failed(alloc::sync::Arc<AssetLoadError>)` - One or more dependencies have failed to load. The underlying [`AssetLoadError`]

**Methods:**

- `fn is_loading(self: &Self) -> bool` - Returns `true` if this instance is [`DependencyLoadState::Loading`]
- `fn is_loaded(self: &Self) -> bool` - Returns `true` if this instance is [`DependencyLoadState::Loaded`]
- `fn is_failed(self: &Self) -> bool` - Returns `true` if this instance is [`DependencyLoadState::Failed`]

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn map_entities<M>(this: & mut Self, mapper: & mut M)`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_asset::server::LoadBuilder

*Struct*

A builder for initiating a more complex load than the one provided by [`AssetServer::load`].

For example, a load may look like:

```ignore
asset_server
    .load_builder()
    .with_settings(settings)
    .override_unapproved()
    .load("my.path")
```

**Generic Parameters:**
- 'a

**Methods:**

- `fn with_settings<S, impl Fn(&mut S) + Send + Sync + 'static>(self: Self, settings: impl Trait) -> Self` - Use the given `settings` function to override the asset's [`AssetLoader`] settings.
- `fn override_unapproved(self: Self) -> Self` - Loads from unapproved paths are allowed, even if
- `fn with_guard<impl Send + Sync + 'static>(self: Self, guard: impl Trait) -> Self` - Sets the guard item that is held during the load.
- `fn load<'b, A, impl Into<AssetPath<'b>>>(self: Self, asset_path: impl Trait) -> Handle<A>` - Begins loading an [`Asset`] of type `A` stored at `path`. This will not block on the asset load. Instead,
- `fn load_erased<'b, impl Into<AssetPath<'b>>>(self: Self, type_id: TypeId, asset_path: impl Trait) -> UntypedHandle` - Same as [`load`](Self::load), but the type of the asset to load is specified by the runtime
- `fn load_untyped<'b, impl Into<AssetPath<'b>>>(self: Self, asset_path: impl Trait) -> Handle<LoadedUntypedAsset>` - Load an asset without knowing its type. The method returns a handle to a [`LoadedUntypedAsset`].
- `fn load_untyped_async<'b, impl Into<AssetPath<'b>>>(self: Self, asset_path: impl Trait) -> Result<UntypedHandle, AssetLoadError>` - Asynchronously load an asset that you do not know the type of statically. If you _do_ know the type of the asset,



## bevy_asset::server::LoadState

*Enum*

The load state of an asset.

**Variants:**
- `NotLoaded` - The asset has not started loading yet
- `Loading` - The asset is in the process of loading.
- `Loaded` - The asset has been loaded and has been added to the [`World`]
- `Failed(alloc::sync::Arc<AssetLoadError>)` - The asset failed to load. The underlying [`AssetLoadError`] is

**Methods:**

- `fn is_loading(self: &Self) -> bool` - Returns `true` if this instance is [`LoadState::Loading`]
- `fn is_loaded(self: &Self) -> bool` - Returns `true` if this instance is [`LoadState::Loaded`]
- `fn is_failed(self: &Self) -> bool` - Returns `true` if this instance is [`LoadState::Failed`]

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn map_entities<M>(this: & mut Self, mapper: & mut M)`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_asset::server::MissingAssetLoaderForExtensionError

*Struct*

An error that occurs when an [`AssetLoader`] is not registered for a given extension.

**Traits:** Eq, Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_asset::server::MissingAssetLoaderForTypeIdError

*Struct*

An error that occurs when an [`AssetLoader`] is not registered for a given [`Asset`] [`TypeId`].

**Fields:**
- `type_id: core::TypeId` - The type ID that was not found.

**Traits:** Eq, Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_asset::server::MissingAssetLoaderForTypeNameError

*Struct*

An error that occurs when an [`AssetLoader`] is not registered for a given [`core::any::type_name`].

**Fields:**
- `type_name: alloc::String` - The type name that was not found.

**Traits:** Eq, Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_asset::server::RecursiveDependencyLoadState

*Enum*

The recursive load state of an asset's dependencies.

**Variants:**
- `NotLoaded` - The asset has not started loading yet
- `Loading` - Dependencies in this asset's dependency tree are still loading
- `Loaded` - Dependencies in this asset's dependency tree have all loaded
- `Failed(alloc::sync::Arc<AssetLoadError>)` - One or more dependencies have failed to load in this asset's dependency

**Methods:**

- `fn is_loading(self: &Self) -> bool` - Returns `true` if this instance is [`RecursiveDependencyLoadState::Loading`]
- `fn is_loaded(self: &Self) -> bool` - Returns `true` if this instance is [`RecursiveDependencyLoadState::Loaded`]
- `fn is_failed(self: &Self) -> bool` - Returns `true` if this instance is [`RecursiveDependencyLoadState::Failed`]

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn map_entities<M>(this: & mut Self, mapper: & mut M)`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_asset::server::RequestedHandleTypeMismatchError

*Struct*

An error that occurs when the requested handle type doesn't match the actual loaded asset type.

**Fields:**
- `path: crate::path::AssetPath<'static>` - The path of the asset.
- `requested: core::TypeId` - The requested type id of handle.
- `actual_asset_name: &'static str` - The actual loaded asset type name.
- `loader_name: &'static str` - The loader name used to load the asset.

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_asset::server::WaitForAssetError

*Enum*

An error when attempting to wait asynchronously for an [`Asset`] to load.

**Variants:**
- `NotLoaded` - The asset is not being loaded; waiting for it is meaningless.
- `Failed(alloc::sync::Arc<AssetLoadError>)` - The asset failed to load.
- `DependencyFailed(alloc::sync::Arc<AssetLoadError>)` - A dependency of the asset failed to load.

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_asset::server::WriteDefaultMetaError

*Enum*

**Variants:**
- `MissingAssetLoader(MissingAssetLoaderForExtensionError)`
- `MissingAssetSource(crate::MissingAssetSourceError)`
- `MissingAssetWriter(crate::MissingAssetWriterError)`
- `FailedToWriteMeta(crate::AssetWriterError)`
- `MetaAlreadyExists`
- `IoErrorFromExistingMetaCheck(alloc::sync::Arc<std::io::Error>)`
- `HttpErrorFromExistingMetaCheck(u16)`

**Trait Implementations:**

- **From**
  - `fn from(source: MissingAssetWriterError) -> Self`
- **From**
  - `fn from(source: MissingAssetSourceError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: AssetWriterError) -> Self`
- **From**
  - `fn from(source: MissingAssetLoaderForExtensionError) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_asset::server::handle_internal_asset_events

*Function*

A system that manages internal [`AssetServer`] events, such as finalizing asset loads.

```rust
fn handle_internal_asset_events(world: & mut World)
```



## bevy_asset::server::publish_asset_server_diagnostics

*Function*

A system publishing asset server statistics to [`bevy_diagnostic`].

```rust
fn publish_asset_server_diagnostics(asset_server: Res<AssetServer>, diagnostics: bevy_diagnostic::Diagnostics)
```



