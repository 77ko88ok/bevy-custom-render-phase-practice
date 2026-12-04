**bevy_asset > transformer**

# Module: transformer

## Contents

**Structs**

- [`IdentityAssetTransformer`](#identityassettransformer) - An identity [`AssetTransformer`] which infallibly returns the input [`Asset`] on transformation.]
- [`TransformedAsset`](#transformedasset) - An [`Asset`] (and any "sub assets") intended to be transformed
- [`TransformedSubAsset`](#transformedsubasset) - A labeled sub-asset of [`TransformedAsset`]

**Traits**

- [`AssetTransformer`](#assettransformer) - Transforms an [`Asset`] of a given [`AssetTransformer::AssetInput`] type to an [`Asset`] of [`AssetTransformer::AssetOutput`] type.

---

## bevy_asset::transformer::AssetTransformer

*Trait*

Transforms an [`Asset`] of a given [`AssetTransformer::AssetInput`] type to an [`Asset`] of [`AssetTransformer::AssetOutput`] type.

This trait is commonly used in association with [`LoadTransformAndSave`](crate::processor::LoadTransformAndSave) to accomplish common asset pipeline workflows.

**Methods:**

- `AssetInput`: The [`Asset`] type which this [`AssetTransformer`] takes as and input.
- `AssetOutput`: The [`Asset`] type which this [`AssetTransformer`] outputs.
- `Settings`: The settings type used by this [`AssetTransformer`].
- `Error`: The type of [error](`std::error::Error`) which could be encountered by this transformer.
- `transform`: Transforms the given [`TransformedAsset`] to [`AssetTransformer::AssetOutput`].



## bevy_asset::transformer::IdentityAssetTransformer

*Struct*

An identity [`AssetTransformer`] which infallibly returns the input [`Asset`] on transformation.]

**Generic Parameters:**
- A

**Methods:**

- `fn new() -> Self` - Creates a new [`IdentityAssetTransformer`] with the correct internal [`PhantomData`] field.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **AssetTransformer**
  - `fn transform<'a>(self: &'a Self, asset: TransformedAsset<<Self as >::AssetInput>, _settings: &'a <Self as >::Settings) -> Result<TransformedAsset<<Self as >::AssetOutput>, <Self as >::Error>`



## bevy_asset::transformer::TransformedAsset

*Struct*

An [`Asset`] (and any "sub assets") intended to be transformed

**Generic Parameters:**
- A

**Methods:**

- `fn from_loaded(asset: ErasedLoadedAsset) -> Option<Self>` - Creates a new [`TransformedAsset`] from `asset` if its internal value matches `A`.
- `fn replace_asset<B>(self: Self, asset: B) -> TransformedAsset<B>` - Creates a new [`TransformedAsset`] from `asset`, transferring the `labeled_assets` from this [`TransformedAsset`] to the new one
- `fn take_labeled_assets<B>(self: & mut Self, labeled_source: TransformedAsset<B>)` - Takes the labeled assets from `labeled_source` and places them in this [`TransformedAsset`]
- `fn get(self: &Self) -> &A` - Retrieves the value of this asset.
- `fn get_mut(self: & mut Self) -> & mut A` - Mutably retrieves the value of this asset.
- `fn get_labeled<B, Q>(self: & mut Self, label: &Q) -> Option<TransformedSubAsset<B>>` - Returns the labeled asset, if it exists and matches this type.
- `fn get_erased_labeled<Q>(self: &Self, label: &Q) -> Option<&ErasedLoadedAsset>` - Returns the type-erased labeled asset, if it exists.
- `fn get_labeled_by_id<B, impl Into<AssetId<B>>>(self: & mut Self, id: impl Trait) -> Option<TransformedSubAsset<B>>` - Returns the labeled asset given its asset ID if it exists and matches the type.
- `fn get_erased_labeled_by_id<impl Into<UntypedAssetId>>(self: &Self, id: impl Trait) -> Option<&ErasedLoadedAsset>` - Returns the type-erased labeled asset, if it exists.
- `fn get_untyped_handle<Q>(self: &Self, label: &Q) -> Option<UntypedHandle>` - Returns the [`UntypedHandle`] of the labeled asset with the provided 'label', if it exists.
- `fn get_handle<Q, B>(self: &Self, label: &Q) -> Option<Handle<B>>` - Returns the [`Handle`] of the labeled asset with the provided 'label', if it exists and is an asset of type `B`
- `fn insert_labeled<impl Into<CowArc<'static, str>>, impl Into<UntypedHandle>, impl Into<ErasedLoadedAsset>>(self: & mut Self, label: impl Trait, handle: impl Trait, asset: impl Trait)` - Adds `asset` as a labeled sub asset using `label` and `handle`
- `fn iter_labels(self: &Self) -> impl Trait` - Iterate over all labels for "labeled assets" in the loaded asset

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_asset::transformer::TransformedSubAsset

*Struct*

A labeled sub-asset of [`TransformedAsset`]

**Generic Parameters:**
- 'a
- A

**Methods:**

- `fn from_loaded(asset: &'a  mut ErasedLoadedAsset) -> Option<Self>` - Creates a new [`TransformedSubAsset`] from `asset` if its internal value matches `A`.
- `fn get(self: &Self) -> &A` - Retrieves the value of this asset.
- `fn get_mut(self: & mut Self) -> & mut A` - Mutably retrieves the value of this asset.
- `fn get_labeled<B, Q>(self: & mut Self, label: &Q) -> Option<TransformedSubAsset<B>>` - Returns the labeled asset, if it exists and matches this type.
- `fn get_erased_labeled<Q>(self: &Self, label: &Q) -> Option<&ErasedLoadedAsset>` - Returns the type-erased labeled asset, if it exists.
- `fn get_labeled_by_id<B, impl Into<AssetId<B>>>(self: & mut Self, id: impl Trait) -> Option<TransformedSubAsset<B>>` - Returns the labeled asset given its asset ID if it exists and matches the type.
- `fn get_erased_labeled_by_id<impl Into<UntypedAssetId>>(self: &Self, id: impl Trait) -> Option<&ErasedLoadedAsset>` - Returns the type-erased labeled asset given its asset ID if it exists.
- `fn get_untyped_handle<Q>(self: &Self, label: &Q) -> Option<UntypedHandle>` - Returns the [`UntypedHandle`] of the labeled asset with the provided 'label', if it exists.
- `fn get_handle<Q, B>(self: &Self, label: &Q) -> Option<Handle<B>>` - Returns the [`Handle`] of the labeled asset with the provided 'label', if it exists and is an asset of type `B`
- `fn insert_labeled<impl Into<CowArc<'static, str>>, impl Into<UntypedHandle>, impl Into<ErasedLoadedAsset>>(self: & mut Self, label: impl Trait, handle: impl Trait, asset: impl Trait)` - Adds `asset` as a labeled sub asset using `label` and `handle`
- `fn iter_labels(self: &Self) -> impl Trait` - Iterate over all labels for "labeled assets" in the loaded asset

**Trait Implementations:**

- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



