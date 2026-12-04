**bevy_asset > saver > SavedAssetBuilder**

# Module: saver::SavedAssetBuilder

## Contents

**Functions**

- [`add_labeled_asset_with_existing_handle`](#add_labeled_asset_with_existing_handle) - Adds a labeled asset with a pre-existing handle.
- [`add_labeled_asset_with_new_handle`](#add_labeled_asset_with_new_handle) - Adds a labeled asset, creates a handle for it, and returns the handle (for use in creating

---

## bevy_asset::saver::SavedAssetBuilder::add_labeled_asset_with_existing_handle

*Function*

Adds a labeled asset with a pre-existing handle.

This is primarily used when attempting to save a (root) asset that you already have an
instance of. Since this root asset instance already must have its fields populated
(including any subasset handles), this function allows you to record the subasset that
should be associated with that handle.

If you do not have a root asset instance (you're creating one from scratch), use
[`Self::add_labeled_asset_with_new_handle`] instead.

```rust
fn add_labeled_asset_with_existing_handle<'b, A, impl Into<CowArc<'b, str>>>(self: & mut Self, label: impl Trait, asset: SavedAsset<'a, 'a, A>, handle: Handle<A>)
```



## bevy_asset::saver::SavedAssetBuilder::add_labeled_asset_with_new_handle

*Function*

Adds a labeled asset, creates a handle for it, and returns the handle (for use in creating
an asset).

This is primarily used when **constructing** a new asset to be saved. Since assets commonly
store handles to their subassets, this function returns a handle that can be stored in your
root asset.

If you already have a root asset instance (which already contains a subasset handle), use
[`Self::add_labeled_asset_with_existing_handle`] instead.

```rust
fn add_labeled_asset_with_new_handle<'b, A, impl Into<CowArc<'b, str>>>(self: & mut Self, label: impl Trait, asset: SavedAsset<'a, 'a, A>) -> Handle<A>
```



