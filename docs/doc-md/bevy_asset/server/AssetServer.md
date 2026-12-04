**bevy_asset > server > AssetServer**

# Module: server::AssetServer

## Contents

**Functions**

- [`add`](#add) - Queues a new asset to be tracked by the [`AssetServer`] and returns a [`Handle`] to it. This can be used to track
- [`get_dependency_load_state`](#get_dependency_load_state) - Retrieves the [`DependencyLoadState`] of a given asset `id`'s dependencies.
- [`get_handles_untyped`](#get_handles_untyped) - Returns all active untyped handles for the given path, if the assets at the given path have already started loading,
- [`get_id_handle`](#get_id_handle) - Get a `Handle` from an `AssetId`.
- [`get_load_state`](#get_load_state) - Retrieves the main [`LoadState`] of a given asset `id`.
- [`get_path_ids`](#get_path_ids) - Returns all active untyped asset IDs for the given path, if the assets at the given path have already started loading,
- [`get_recursive_dependency_load_state`](#get_recursive_dependency_load_state) - Retrieves the main [`RecursiveDependencyLoadState`] of a given asset `id`'s recursive dependencies.
- [`is_loaded_with_dependencies`](#is_loaded_with_dependencies) - Convenience method that returns true if the asset, all of its dependencies, and all of its recursive
- [`load`](#load) - Begins loading an [`Asset`] of type `A` stored at `path`. This will not block on the asset load. Instead,
- [`load_builder`](#load_builder) - Returns a [`LoadBuilder`] that can be used to start more complex loads. See [`LoadBuilder`]
- [`load_folder`](#load_folder) - Loads all assets from the specified folder recursively. The [`LoadedFolder`] asset (when it loads) will
- [`load_state`](#load_state) - Retrieves the main [`LoadState`] of a given asset `id`.
- [`register_asset`](#register_asset) - Registers a new [`Asset`] type. [`Asset`] types must be registered before assets of that type can be loaded.
- [`wait_for_asset`](#wait_for_asset) - Returns a future that will suspend until the specified asset and its dependencies finish
- [`wait_for_asset_untyped`](#wait_for_asset_untyped) - Returns a future that will suspend until the specified asset and its dependencies finish

---

## bevy_asset::server::AssetServer::add

*Function*

Queues a new asset to be tracked by the [`AssetServer`] and returns a [`Handle`] to it. This can be used to track
dependencies of assets created at runtime.

After the asset has been fully loaded by the [`AssetServer`], it will show up in the relevant [`Assets`] storage.

```rust
fn add<A>(self: &Self, asset: A) -> Handle<A>
```



## bevy_asset::server::AssetServer::get_dependency_load_state

*Function*

Retrieves the [`DependencyLoadState`] of a given asset `id`'s dependencies.

Note that this is only the load state of direct dependencies of the root asset. To get
the load state of the root asset itself or its recursive dependencies, see
[`AssetServer::get_load_state`] and [`AssetServer::get_recursive_dependency_load_state`] respectively.

```rust
fn get_dependency_load_state<impl Into<UntypedAssetId>>(self: &Self, id: impl Trait) -> Option<DependencyLoadState>
```



## bevy_asset::server::AssetServer::get_handles_untyped

*Function*

Returns all active untyped handles for the given path, if the assets at the given path have already started loading,
or are still "alive".
Multiple handles will be returned in the event that a single path is used by multiple [`AssetLoader`]'s.

```rust
fn get_handles_untyped<'a, impl Into<AssetPath<'a>>>(self: &Self, path: impl Trait) -> Vec<UntypedHandle>
```



## bevy_asset::server::AssetServer::get_id_handle

*Function*

Get a `Handle` from an `AssetId`.

This only returns `Some` if `id` is derived from a `Handle` that was
loaded through an `AssetServer`, otherwise it returns `None`.

Consider using [`Assets::get_strong_handle`] in the case the `Handle`
comes from [`Assets::add`].

```rust
fn get_id_handle<A>(self: &Self, id: AssetId<A>) -> Option<Handle<A>>
```



## bevy_asset::server::AssetServer::get_load_state

*Function*

Retrieves the main [`LoadState`] of a given asset `id`.

Note that this is "just" the root asset load state. To get the load state of
its dependencies or recursive dependencies, see [`AssetServer::get_dependency_load_state`]
and [`AssetServer::get_recursive_dependency_load_state`] respectively.

```rust
fn get_load_state<impl Into<UntypedAssetId>>(self: &Self, id: impl Trait) -> Option<LoadState>
```



## bevy_asset::server::AssetServer::get_path_ids

*Function*

Returns all active untyped asset IDs for the given path, if the assets at the given path have already started loading,
or are still "alive".
Multiple IDs will be returned in the event that a single path is used by multiple [`AssetLoader`]'s.

```rust
fn get_path_ids<'a, impl Into<AssetPath<'a>>>(self: &Self, path: impl Trait) -> Vec<UntypedAssetId>
```



## bevy_asset::server::AssetServer::get_recursive_dependency_load_state

*Function*

Retrieves the main [`RecursiveDependencyLoadState`] of a given asset `id`'s recursive dependencies.

Note that this is only the load state of recursive dependencies of the root asset. To get
the load state of the root asset itself or its direct dependencies only, see
[`AssetServer::get_load_state`] and [`AssetServer::get_dependency_load_state`] respectively.

```rust
fn get_recursive_dependency_load_state<impl Into<UntypedAssetId>>(self: &Self, id: impl Trait) -> Option<RecursiveDependencyLoadState>
```



## bevy_asset::server::AssetServer::is_loaded_with_dependencies

*Function*

Convenience method that returns true if the asset, all of its dependencies, and all of its recursive
dependencies have been loaded.

```rust
fn is_loaded_with_dependencies<impl Into<UntypedAssetId>>(self: &Self, id: impl Trait) -> bool
```



## bevy_asset::server::AssetServer::load

*Function*

Begins loading an [`Asset`] of type `A` stored at `path`. This will not block on the asset load. Instead,
it returns a "strong" [`Handle`]. When the [`Asset`] is loaded (and enters [`LoadState::Loaded`]), it will be added to the
associated [`Assets`] resource.

Note that if the asset at this path is already loaded, this function will return the existing handle,
and will not waste work spawning a new load task.

In case the file path contains a hashtag (`#`), the `path` must be specified using [`Path`]
or [`AssetPath`] because otherwise the hashtag would be interpreted as separator between
the file path and the label. For example:

```no_run
# use bevy_asset::{AssetServer, Handle, LoadedUntypedAsset};
# use bevy_ecs::prelude::Res;
# use std::path::Path;
// `#path` is a label.
# fn setup(asset_server: Res<AssetServer>) {
# let handle: Handle<LoadedUntypedAsset> =
asset_server.load("some/file#path");

// `#path` is part of the file name.
# let handle: Handle<LoadedUntypedAsset> =
asset_server.load(Path::new("some/file#path"));
# }
```

Furthermore, if you need to load a file with a hashtag in its name _and_ a label, you can
manually construct an [`AssetPath`].

```no_run
# use bevy_asset::{AssetPath, AssetServer, Handle, LoadedUntypedAsset};
# use bevy_ecs::prelude::Res;
# use std::path::Path;
# fn setup(asset_server: Res<AssetServer>) {
# let handle: Handle<LoadedUntypedAsset> =
asset_server.load(AssetPath::from_path(Path::new("some/file#path")).with_label("subasset"));
# }
```

You can check the asset's load state by reading [`AssetEvent`] events, calling [`AssetServer::load_state`], or checking
the [`Assets`] storage to see if the [`Asset`] exists yet.

The asset load will fail and an error will be printed to the logs if the asset stored at `path` is not of type `A`.

```rust
fn load<'a, A, impl Into<AssetPath<'a>>>(self: &Self, path: impl Trait) -> Handle<A>
```



## bevy_asset::server::AssetServer::load_builder

*Function*

Returns a [`LoadBuilder`] that can be used to start more complex loads. See [`LoadBuilder`]
for details.

```rust
fn load_builder(self: &Self) -> LoadBuilder
```



## bevy_asset::server::AssetServer::load_folder

*Function*

Loads all assets from the specified folder recursively. The [`LoadedFolder`] asset (when it loads) will
contain handles to all assets in the folder. You can wait for all assets to load by checking the [`LoadedFolder`]'s
[`RecursiveDependencyLoadState`].

Loading the same folder multiple times will return the same handle. If the `file_watcher`
feature is enabled, [`LoadedFolder`] handles will reload when a file in the folder is
removed, added or moved. This includes files in subdirectories and moving, adding,
or removing complete subdirectories.

```rust
fn load_folder<'a, impl Into<AssetPath<'a>>>(self: &Self, path: impl Trait) -> Handle<LoadedFolder>
```



## bevy_asset::server::AssetServer::load_state

*Function*

Retrieves the main [`LoadState`] of a given asset `id`.

This is the same as [`AssetServer::get_load_state`] except the result is unwrapped. If
the result is None, [`LoadState::NotLoaded`] is returned.

```rust
fn load_state<impl Into<UntypedAssetId>>(self: &Self, id: impl Trait) -> LoadState
```



## bevy_asset::server::AssetServer::register_asset

*Function*

Registers a new [`Asset`] type. [`Asset`] types must be registered before assets of that type can be loaded.

```rust
fn register_asset<A>(self: &Self, assets: &Assets<A>)
```



## bevy_asset::server::AssetServer::wait_for_asset

*Function*

Returns a future that will suspend until the specified asset and its dependencies finish
loading.

# Errors

This will return an error if the asset or any of its dependencies fail to load,
or if the asset has not been queued up to be loaded.

```rust
fn wait_for_asset<A>(self: &Self, handle: &Handle<A>) -> Result<(), WaitForAssetError>
```



## bevy_asset::server::AssetServer::wait_for_asset_untyped

*Function*

Returns a future that will suspend until the specified asset and its dependencies finish
loading.

# Errors

This will return an error if the asset or any of its dependencies fail to load,
or if the asset has not been queued up to be loaded.

```rust
fn wait_for_asset_untyped(self: &Self, handle: &UntypedHandle) -> Result<(), WaitForAssetError>
```



