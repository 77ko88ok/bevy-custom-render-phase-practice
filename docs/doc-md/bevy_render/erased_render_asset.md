**bevy_render > erased_render_asset**

# Module: erased_render_asset

## Contents

**Structs**

- [`AssetExtractionSystems`](#assetextractionsystems) - The system set during which we extract modified assets to the render world.
- [`ErasedRenderAssetPlugin`](#erasedrenderassetplugin) - This plugin extracts the changed assets from the "app world" into the "render world"
- [`ErasedRenderAssets`](#erasedrenderassets) - Stores all GPU representations ([`ErasedRenderAsset`])
- [`ExtractedAssets`](#extractedassets) - Temporarily stores the extracted and removed assets of the current frame.
- [`PrepareNextFrameAssets`](#preparenextframeassets) - All assets that should be prepared next frame.

**Enums**

- [`PrepareAssetError`](#prepareasseterror)

**Functions**

- [`prepare_erased_assets`](#prepare_erased_assets) - This system prepares all assets of the corresponding [`ErasedRenderAsset::SourceAsset`] type

**Traits**

- [`ErasedRenderAsset`](#erasedrenderasset) - Describes how an asset gets extracted and prepared for rendering.
- [`ErasedRenderAssetDependency`](#erasedrenderassetdependency)

---

## bevy_render::erased_render_asset::AssetExtractionSystems

*Struct*

The system set during which we extract modified assets to the render world.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_render::erased_render_asset::ErasedRenderAsset

*Trait*

Describes how an asset gets extracted and prepared for rendering.

In the [`ExtractSchedule`] step the [`ErasedRenderAsset::SourceAsset`] is transferred
from the "main world" into the "render world".

After that in the [`RenderSystems::PrepareAssets`] step the extracted asset
is transformed into its GPU-representation of type [`ErasedRenderAsset`].

**Methods:**

- `SourceAsset`: The representation of the asset in the "main world".
- `ErasedAsset`: The target representation of the asset in the "render world".
- `Param`: Specifies all ECS data required by [`ErasedRenderAsset::prepare_asset`].
- `asset_usage`: Whether or not to unload the asset after extracting it to the render world.
- `byte_len`: Size of the data the asset will upload to the gpu. Specifying a return value
- `prepare_asset`: Prepares the [`ErasedRenderAsset::SourceAsset`] for the GPU by transforming it into a [`ErasedRenderAsset`].
- `unload_asset`: Called whenever the [`ErasedRenderAsset::SourceAsset`] has been removed.



## bevy_render::erased_render_asset::ErasedRenderAssetDependency

*Trait*

**Methods:**

- `register_system`



## bevy_render::erased_render_asset::ErasedRenderAssetPlugin

*Struct*

This plugin extracts the changed assets from the "app world" into the "render world"
and prepares them for the GPU. They can then be accessed from the [`ErasedRenderAssets`] resource.

Therefore it sets up the [`ExtractSchedule`] and
[`RenderSystems::PrepareAssets`] steps for the specified [`ErasedRenderAsset`].

The `AFTER` generic parameter can be used to specify that `A::prepare_asset` should not be run until
`prepare_assets::<AFTER>` has completed. This allows the `prepare_asset` function to depend on another
prepared [`ErasedRenderAsset`], for example `Mesh::prepare_asset` relies on `ErasedRenderAssets::<GpuImage>` for morph
targets, so the plugin is created as `ErasedRenderAssetPlugin::<RenderMesh, GpuImage>::default()`.

**Generic Parameters:**
- A
- AFTER

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
  - `fn finish(self: &Self, app: & mut App)`



## bevy_render::erased_render_asset::ErasedRenderAssets

*Struct*

Stores all GPU representations ([`ErasedRenderAsset`])
of [`ErasedRenderAsset::SourceAsset`] as long as they exist.

**Generic Parameters:**
- ERA

**Tuple Struct**: `()`

**Methods:**

- `fn get<impl Into<UntypedAssetId>>(self: &Self, id: impl Trait) -> Option<&ERA>`
- `fn get_mut<impl Into<UntypedAssetId>>(self: & mut Self, id: impl Trait) -> Option<& mut ERA>`
- `fn insert<impl Into<UntypedAssetId>>(self: & mut Self, id: impl Trait, value: ERA) -> Option<ERA>`
- `fn remove<impl Into<UntypedAssetId>>(self: & mut Self, id: impl Trait) -> Option<ERA>`
- `fn iter(self: &Self) -> impl Trait`
- `fn iter_mut(self: & mut Self) -> impl Trait`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_render::erased_render_asset::ExtractedAssets

*Struct*

Temporarily stores the extracted and removed assets of the current frame.

**Generic Parameters:**
- A

**Fields:**
- `extracted: Vec<(bevy_asset::AssetId<<A as >::SourceAsset>, <A as >::SourceAsset)>` - The assets extracted this frame.
- `removed: bevy_platform::collections::HashSet<bevy_asset::AssetId<<A as >::SourceAsset>>` - IDs of the assets that were removed this frame.
- `modified: bevy_platform::collections::HashSet<bevy_asset::AssetId<<A as >::SourceAsset>>` - IDs of the assets that were modified this frame.
- `added: bevy_platform::collections::HashSet<bevy_asset::AssetId<<A as >::SourceAsset>>` - IDs of the assets that were added this frame.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_render::erased_render_asset::PrepareAssetError

*Enum*

**Generic Parameters:**
- E

**Variants:**
- `RetryNextUpdate(E)`
- `AsBindGroupError(crate::render_resource::AsBindGroupError)`

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_render::erased_render_asset::PrepareNextFrameAssets

*Struct*

All assets that should be prepared next frame.

**Generic Parameters:**
- A

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_render::erased_render_asset::prepare_erased_assets

*Function*

This system prepares all assets of the corresponding [`ErasedRenderAsset::SourceAsset`] type
which where extracted this frame for the GPU.

```rust
fn prepare_erased_assets<A>(extracted_assets: bevy_ecs::ResMut<ExtractedAssets<A>>, render_assets: bevy_ecs::ResMut<ErasedRenderAssets<<A as >::ErasedAsset>>, prepare_next_frame: bevy_ecs::ResMut<PrepareNextFrameAssets<A>>, param: bevy_ecs::StaticSystemParam<<A as ErasedRenderAsset>::Param>, bpf: crate::Res<bevy_render::render_asset::RenderAssetBytesPerFrameLimiter>)
```



