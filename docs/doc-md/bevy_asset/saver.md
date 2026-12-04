**bevy_asset > saver**

# Module: saver

## Contents

**Structs**

- [`ErasedSavedAsset`](#erasedsavedasset)
- [`SavedAsset`](#savedasset) - An [`Asset`] (and any labeled "sub assets") intended to be saved.
- [`SavedAssetBuilder`](#savedassetbuilder) - A builder for creating [`SavedAsset`] instances (for use with asset saving).

**Enums**

- [`SaveAssetError`](#saveasseterror) - An error occurring when saving an asset.

**Functions**

- [`save_using_saver`](#save_using_saver) - Saves `asset` to `path` using the provided `saver` and `settings`.

**Traits**

- [`AssetSaver`](#assetsaver) - Saves an [`Asset`] of a given [`AssetSaver::Asset`] type. [`AssetSaver::OutputLoader`] will then be used to load the saved asset
- [`ErasedAssetSaver`](#erasedassetsaver) - A type-erased dynamic variant of [`AssetSaver`] that allows callers to save assets without knowing the actual type of the [`AssetSaver`].

---

## bevy_asset::saver::AssetSaver

*Trait*

Saves an [`Asset`] of a given [`AssetSaver::Asset`] type. [`AssetSaver::OutputLoader`] will then be used to load the saved asset
in the final deployed application. The saver should produce asset bytes in a format that [`AssetSaver::OutputLoader`] can read.

This trait is generally used in concert with [`AssetWriter`](crate::io::AssetWriter) to write assets as bytes.

For a version of this trait that can load assets, see [`AssetLoader`].

Note: This is currently only leveraged by the [`AssetProcessor`](crate::processor::AssetProcessor), and does not provide a
suitable interface for general purpose asset persistence. See [github issue #11216](https://github.com/bevyengine/bevy/issues/11216).


**Methods:**

- `Asset`: The top level [`Asset`] saved by this [`AssetSaver`].
- `Settings`: The settings type used by this [`AssetSaver`].
- `OutputLoader`: The type of [`AssetLoader`] used to load this [`Asset`]
- `Error`: The type of [error](`std::error::Error`) which could be encountered by this saver.
- `save`: Saves the given runtime [`Asset`] by writing it to a byte format using `writer`. The passed in `settings` can influence how the



## bevy_asset::saver::ErasedAssetSaver

*Trait*

A type-erased dynamic variant of [`AssetSaver`] that allows callers to save assets without knowing the actual type of the [`AssetSaver`].

**Methods:**

- `save`: Saves the given runtime [`ErasedLoadedAsset`] by writing it to a byte format using `writer`. The passed in `settings` can influence how the
- `type_name`: The type name of the [`AssetSaver`].



## bevy_asset::saver::ErasedSavedAsset

*Struct*

**Generic Parameters:**
- 'a
- 'b

**Methods:**

- `fn downcast<'b, A>(self: &'b Self) -> Option<SavedAsset<'a, 'b, A>>` - Attempts to downcast this erased asset into type `A`.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_asset::saver::SaveAssetError

*Enum*

An error occurring when saving an asset.

**Variants:**
- `MissingSource(crate::MissingAssetSourceError)`
- `MissingWriter(crate::MissingAssetWriterError)`
- `WriterError(crate::AssetWriterError)` - Encountered an [`AssetWriterError`] while saving the asset.
- `SaverError(alloc::sync::Arc<bevy_ecs::error::BevyError>)` - Failed to save the asset due to an error from the saver.

**Trait Implementations:**

- **From**
  - `fn from(source: AssetWriterError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: MissingAssetWriterError) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: MissingAssetSourceError) -> Self`



## bevy_asset::saver::SavedAsset

*Struct*

An [`Asset`] (and any labeled "sub assets") intended to be saved.

**Generic Parameters:**
- 'a
- 'b
- A

**Methods:**

- `fn from_loaded(asset: &'a ErasedLoadedAsset) -> Option<Self>` - Creates a new [`SavedAsset`] from `asset` if its internal value matches `A`.
- `fn from_transformed(asset: &'a TransformedAsset<A>) -> Self` - Creates a new [`SavedAsset`] from the a [`TransformedAsset`]
- `fn from_asset(value: &'a A) -> Self` - Creates a new [`SavedAsset`] holding only the provided value with no labeled assets.
- `fn upcast(self: Self) -> ErasedSavedAsset<'a, 'a>` - Casts this typed asset into its type-erased form.
- `fn get(self: &Self) -> &'a A` - Retrieves the value of this asset.
- `fn get_labeled<B, impl AsRef<str>>(self: &Self, label: impl Trait) -> Option<SavedAsset<'a, B>>` - Returns the labeled asset, if it exists and matches this type.
- `fn get_erased_labeled<impl AsRef<str>>(self: &Self, label: impl Trait) -> Option<&ErasedSavedAsset<'a>>` - Returns the type-erased labeled asset, if it exists and matches this type.
- `fn get_labeled_by_id<B, impl Into<AssetId<B>>>(self: &Self, id: impl Trait) -> Option<SavedAsset<'a, B>>` - Returns the labeled asset given its asset ID if it exists and matches the type.
- `fn get_erased_labeled_by_id<impl Into<UntypedAssetId>>(self: &Self, id: impl Trait) -> Option<&ErasedSavedAsset<'a>>` - Returns the type-erased labeled asset given its asset ID if it exists.
- `fn get_untyped_handle<impl AsRef<str>>(self: &Self, label: impl Trait) -> Option<UntypedHandle>` - Returns the [`UntypedHandle`] of the labeled asset with the provided 'label', if it exists.
- `fn get_handle<B, impl AsRef<str>>(self: &Self, label: impl Trait) -> Option<Handle<B>>` - Returns the [`Handle`] of the labeled asset with the provided 'label', if it exists and is an asset of type `B`
- `fn iter_labels(self: &Self) -> impl Trait` - Iterate over all labels for "labeled assets" in the loaded asset

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_asset::saver::SavedAssetBuilder

*Struct*

A builder for creating [`SavedAsset`] instances (for use with asset saving).

This is commonly used in tandem with [`save_using_saver`].

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(asset_server: AssetServer, asset_path: AssetPath<'static>) -> Self` - Creates a new builder for the given `asset_path` and using the `asset_server` to back its
- `fn add_labeled_asset_with_new_handle<'b, A, impl Into<CowArc<'b, str>>>(self: & mut Self, label: impl Trait, asset: SavedAsset<'a, 'a, A>) -> Handle<A>` - Adds a labeled asset, creates a handle for it, and returns the handle (for use in creating
- `fn add_labeled_asset_with_existing_handle<'b, A, impl Into<CowArc<'b, str>>>(self: & mut Self, label: impl Trait, asset: SavedAsset<'a, 'a, A>, handle: Handle<A>)` - Adds a labeled asset with a pre-existing handle.
- `fn add_labeled_asset_with_new_handle_erased<'b, impl Into<CowArc<'b, str>>>(self: & mut Self, label: impl Trait, asset: ErasedSavedAsset<'a, 'a>) -> UntypedHandle` - Same as [`Self::add_labeled_asset_with_new_handle`], but type-erased to allow for dynamic
- `fn add_labeled_asset_with_existing_handle_erased<'b, impl Into<CowArc<'b, str>>>(self: & mut Self, label: impl Trait, asset: ErasedSavedAsset<'a, 'a>, handle: UntypedHandle)` - Same as [`Self::add_labeled_asset_with_existing_handle`], but type-erased to allow for
- `fn build<'b, A>(self: Self, asset: &'b A) -> SavedAsset<'b, 'b, A>` - Creates the final saved asset from this builder.



## bevy_asset::saver::save_using_saver

*Function*

Saves `asset` to `path` using the provided `saver` and `settings`.

```rust
fn save_using_saver<S>(asset_server: crate::AssetServer, saver: &S, path: &crate::AssetPath, asset: SavedAsset<<S as >::Asset>, settings: &<S as >::Settings) -> Result<(), SaveAssetError>
```



