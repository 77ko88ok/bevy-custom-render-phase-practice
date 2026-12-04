**bevy_asset > loader > LoadContext**

# Module: loader::LoadContext

## Contents

**Functions**

- [`add_loaded_labeled_asset`](#add_loaded_labeled_asset) - Add a [`LoadedAsset`] that is a "labeled sub asset" of the root path of this load context.
- [`begin_labeled_asset`](#begin_labeled_asset) - Begins a new labeled asset load. Use the returned [`LoadContext`] to load
- [`finish`](#finish) - "Finishes" this context by populating the final [`Asset`] value.
- [`labeled_asset_scope`](#labeled_asset_scope) - Creates a new [`LoadContext`] for the given `label`. The `load` function is responsible for loading an [`Asset`] of
- [`load`](#load) - Retrieves a handle for the asset at the given path and adds that path as a dependency of the asset.
- [`load_builder`](#load_builder) - Create a builder for loading nested assets in this context.
- [`read_asset_bytes`](#read_asset_bytes) - Reads the asset at the given path and returns its bytes

---

## bevy_asset::loader::LoadContext::add_loaded_labeled_asset

*Function*

Add a [`LoadedAsset`] that is a "labeled sub asset" of the root path of this load context.
This can be used in combination with [`LoadContext::begin_labeled_asset`] to parallelize
sub asset loading.

See [`AssetPath`] for more on labeled assets.

```rust
fn add_loaded_labeled_asset<A, impl Into<CowArc<'static, str>>>(self: & mut Self, label: impl Trait, loaded_asset: LoadedAsset<A>) -> Handle<A>
```



## bevy_asset::loader::LoadContext::begin_labeled_asset

*Function*

Begins a new labeled asset load. Use the returned [`LoadContext`] to load
dependencies for the new asset and call [`LoadContext::finish`] to finalize the asset load.
When finished, make sure you call [`LoadContext::add_loaded_labeled_asset`] to add the results back to the parent
context.
Prefer [`LoadContext::labeled_asset_scope`] when possible, which will automatically add
the labeled [`LoadContext`] back to the parent context.
[`LoadContext::begin_labeled_asset`] exists largely to enable parallel asset loading.

See [`AssetPath`] for more on labeled assets.

```no_run
# use bevy_asset::{Asset, LoadContext};
# use bevy_reflect::TypePath;
# #[derive(Asset, TypePath, Default)]
# struct Image;
# let load_context: LoadContext = panic!();
let mut handles = Vec::new();
for i in 0..2 {
    let labeled = load_context.begin_labeled_asset();
    handles.push(std::thread::spawn(move || {
        (i.to_string(), labeled.finish(Image::default()))
    }));
}

for handle in handles {
    let (label, loaded_asset) = handle.join().unwrap();
    load_context.add_loaded_labeled_asset(label, loaded_asset);
}
```

```rust
fn begin_labeled_asset(self: &Self) -> LoadContext
```



## bevy_asset::loader::LoadContext::finish

*Function*

"Finishes" this context by populating the final [`Asset`] value.

```rust
fn finish<A>(self: Self, value: A) -> LoadedAsset<A>
```



## bevy_asset::loader::LoadContext::labeled_asset_scope

*Function*

Creates a new [`LoadContext`] for the given `label`. The `load` function is responsible for loading an [`Asset`] of
type `A`. `load` will be called immediately and the result will be used to finalize the [`LoadContext`], resulting in a new
[`LoadedAsset`], which is registered under the `label` label.

This exists to remove the need to manually call [`LoadContext::begin_labeled_asset`] and then manually register the
result with [`LoadContext::add_loaded_labeled_asset`].

See [`AssetPath`] for more on labeled assets.

```rust
fn labeled_asset_scope<A, E, impl Into<CowArc<'static, str>>, impl FnOnce(&mut LoadContext) -> Result<A, E>>(self: & mut Self, label: impl Trait, load: impl Trait) -> Result<Handle<A>, E>
```



## bevy_asset::loader::LoadContext::load

*Function*

Retrieves a handle for the asset at the given path and adds that path as a dependency of the asset.
If the current context is a normal [`AssetServer::load`], an actual asset load will be kicked off immediately, which ensures the load happens
as soon as possible.
"Normal loads" kicked from within a normal Bevy App will generally configure the context to kick off loads immediately.
If the current context is configured to not load dependencies automatically (ex: [`AssetProcessor`](crate::processor::AssetProcessor)),
a load will not be kicked off automatically. It is then the calling context's responsibility to begin a load if necessary.

If you need to override asset settings, asset type, or load directly, please see [`LoadContext::load_builder`].

```rust
fn load<'b, A, impl Into<AssetPath<'b>>>(self: & mut Self, path: impl Trait) -> Handle<A>
```



## bevy_asset::loader::LoadContext::load_builder

*Function*

Create a builder for loading nested assets in this context.

```rust
fn load_builder(self: & mut Self) -> NestedLoadBuilder<'a>
```



## bevy_asset::loader::LoadContext::read_asset_bytes

*Function*

Reads the asset at the given path and returns its bytes

```rust
fn read_asset_bytes<'b, 'c, impl Into<AssetPath<'c>>>(self: &'b  mut Self, path: impl Trait) -> Result<Vec<u8>, ReadAssetBytesError>
```



