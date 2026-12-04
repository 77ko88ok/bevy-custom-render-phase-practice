**bevy_asset > server > LoadBuilder**

# Module: server::LoadBuilder

## Contents

**Functions**

- [`load`](#load) - Begins loading an [`Asset`] of type `A` stored at `path`. This will not block on the asset load. Instead,
- [`load_erased`](#load_erased) - Same as [`load`](Self::load), but the type of the asset to load is specified by the runtime
- [`load_untyped`](#load_untyped) - Load an asset without knowing its type. The method returns a handle to a [`LoadedUntypedAsset`].
- [`override_unapproved`](#override_unapproved) - Loads from unapproved paths are allowed, even if
- [`with_settings`](#with_settings) - Use the given `settings` function to override the asset's [`AssetLoader`] settings.

---

## bevy_asset::server::LoadBuilder::load

*Function*

Begins loading an [`Asset`] of type `A` stored at `path`. This will not block on the asset load. Instead,
it returns a "strong" [`Handle`]. When the [`Asset`] is loaded (and enters [`LoadState::Loaded`]), it will be added to the
associated [`Assets`] resource.

Note that if the asset at this path is already loaded, this function will return the existing handle,
and will not waste work spawning a new load task.

This matches the behavior of [`AssetServer::load`], but supporting all other features of the
builder. See its docs for more details.

```rust
fn load<'b, A, impl Into<AssetPath<'b>>>(self: Self, asset_path: impl Trait) -> Handle<A>
```



## bevy_asset::server::LoadBuilder::load_erased

*Function*

Same as [`load`](Self::load), but the type of the asset to load is specified by the runtime
`type_id`.

```rust
fn load_erased<'b, impl Into<AssetPath<'b>>>(self: Self, type_id: TypeId, asset_path: impl Trait) -> UntypedHandle
```



## bevy_asset::server::LoadBuilder::load_untyped

*Function*

Load an asset without knowing its type. The method returns a handle to a [`LoadedUntypedAsset`].

Once the [`LoadedUntypedAsset`] is loaded, an untyped handle for the requested path can be
retrieved from it.

```
use bevy_asset::{Assets, Handle, LoadedUntypedAsset};
use bevy_ecs::system::Res;
use bevy_ecs::resource::Resource;

#[derive(Resource)]
struct LoadingUntypedHandle(Handle<LoadedUntypedAsset>);

fn resolve_loaded_untyped_handle(loading_handle: Res<LoadingUntypedHandle>, loaded_untyped_assets: Res<Assets<LoadedUntypedAsset>>) {
    if let Some(loaded_untyped_asset) = loaded_untyped_assets.get(&loading_handle.0) {
        let handle = loaded_untyped_asset.handle.clone();
        // continue working with `handle` which points to the asset at the originally requested path
    }
}
```

This indirection enables a non blocking load of an untyped asset, since I/O is
required to figure out the asset type before a handle can be created.

```rust
fn load_untyped<'b, impl Into<AssetPath<'b>>>(self: Self, asset_path: impl Trait) -> Handle<LoadedUntypedAsset>
```



## bevy_asset::server::LoadBuilder::override_unapproved

*Function*

Loads from unapproved paths are allowed, even if
[`AssetPlugin::unapproved_path_mode`](crate::AssetPlugin::unapproved_path_mode) is
[`Deny`](crate::UnapprovedPathMode::Deny).

```rust
fn override_unapproved(self: Self) -> Self
```



## bevy_asset::server::LoadBuilder::with_settings

*Function*

Use the given `settings` function to override the asset's [`AssetLoader`] settings.

The type `S` must match the configured [`AssetLoader::Settings`] or `settings` changes will
be ignored and an error will be printed to the log.

Repeatedly calling this method will "chain" the operations (matching the order of these
calls).

```rust
fn with_settings<S, impl Fn(&mut S) + Send + Sync + 'static>(self: Self, settings: impl Trait) -> Self
```



