**bevy_render > render_asset**

# Module: render_asset

## Contents

**Structs**

- [`AssetExtractionSystems`](#assetextractionsystems) - The system set during which we extract modified assets to the render world.
- [`ExtractedAssets`](#extractedassets) - Temporarily stores the extracted and removed assets of the current frame.
- [`PrepareNextFrameAssets`](#preparenextframeassets) - All assets that should be prepared next frame.
- [`RenderAssetBytesPerFrame`](#renderassetbytesperframe) - A resource that defines the amount of data allowed to be transferred from CPU to GPU
- [`RenderAssetBytesPerFrameLimiter`](#renderassetbytesperframelimiter) - A render-world resource that facilitates limiting the data transferred from CPU to GPU
- [`RenderAssetPlugin`](#renderassetplugin) - This plugin extracts the changed assets from the "app world" into the "render world"
- [`RenderAssets`](#renderassets) - Stores all GPU representations ([`RenderAsset`])

**Enums**

- [`AssetExtractionError`](#assetextractionerror) - Error returned when an asset due for extraction has already been extracted
- [`PrepareAssetError`](#prepareasseterror)

**Functions**

- [`extract_render_asset_bytes_per_frame`](#extract_render_asset_bytes_per_frame)
- [`prepare_assets`](#prepare_assets) - This system prepares all assets of the corresponding [`RenderAsset::SourceAsset`] type
- [`reset_render_asset_bytes_per_frame`](#reset_render_asset_bytes_per_frame)

**Traits**

- [`RenderAsset`](#renderasset) - Describes how an asset gets extracted and prepared for rendering.
- [`RenderAssetDependency`](#renderassetdependency)

---

## bevy_render::render_asset::AssetExtractionError

*Enum*

Error returned when an asset due for extraction has already been extracted

**Variants:**
- `AlreadyExtracted`
- `NoExtractionImplementation`

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_render::render_asset::AssetExtractionSystems

*Struct*

The system set during which we extract modified assets to the render world.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## bevy_render::render_asset::ExtractedAssets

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



## bevy_render::render_asset::PrepareAssetError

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



## bevy_render::render_asset::PrepareNextFrameAssets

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



## bevy_render::render_asset::RenderAsset

*Trait*

Describes how an asset gets extracted and prepared for rendering.

In the [`ExtractSchedule`] step the [`RenderAsset::SourceAsset`] is transferred
from the "main world" into the "render world".

After that in the [`RenderSystems::PrepareAssets`] step the extracted asset
is transformed into its GPU-representation of type [`RenderAsset`].

**Methods:**

- `SourceAsset`: The representation of the asset in the "main world".
- `Param`: Specifies all ECS data required by [`RenderAsset::prepare_asset`].
- `asset_usage`: Whether or not to unload the asset after extracting it to the render world.
- `byte_len`: Size of the data the asset will upload to the gpu. Specifying a return value
- `prepare_asset`: Prepares the [`RenderAsset::SourceAsset`] for the GPU by transforming it into a [`RenderAsset`].
- `unload_asset`: Called whenever the [`RenderAsset::SourceAsset`] has been removed.
- `take_gpu_data`: Make a copy of the asset to be moved to the `RenderWorld` / gpu. Heavy internal data (pixels, vertex attributes)



## bevy_render::render_asset::RenderAssetBytesPerFrame

*Struct*

A resource that defines the amount of data allowed to be transferred from CPU to GPU
each frame, preventing choppy frames at the cost of waiting longer for GPU assets
to become available.

**Fields:**
- `max_bytes: Option<usize>`

**Methods:**

- `fn new(max_bytes: usize) -> Self` - `max_bytes`: the number of bytes to write per frame.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_render::render_asset::RenderAssetBytesPerFrameLimiter

*Struct*

A render-world resource that facilitates limiting the data transferred from CPU to GPU
each frame, preventing choppy frames at the cost of waiting longer for GPU assets
to become available.

**Fields:**
- `max_bytes: Option<usize>` - Populated by [`RenderAssetBytesPerFrame`] during extraction.
- `bytes_written: core::sync::atomic::AtomicUsize` - Bytes written this frame.

**Methods:**

- `fn reset(self: & mut Self)` - Reset the available bytes. Called once per frame during extraction by [`crate::RenderPlugin`].
- `fn available_bytes(self: &Self, required_bytes: usize) -> usize` - Check how many bytes are available for writing.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_render::render_asset::RenderAssetDependency

*Trait*

**Methods:**

- `register_system`



## bevy_render::render_asset::RenderAssetPlugin

*Struct*

This plugin extracts the changed assets from the "app world" into the "render world"
and prepares them for the GPU. They can then be accessed from the [`RenderAssets`] resource.

Therefore it sets up the [`ExtractSchedule`] and
[`RenderSystems::PrepareAssets`] steps for the specified [`RenderAsset`].

The `AFTER` generic parameter can be used to specify that `A::prepare_asset` should not be run until
`prepare_assets::<AFTER>` has completed. This allows the `prepare_asset` function to depend on another
prepared [`RenderAsset`], for example `Mesh::prepare_asset` relies on `RenderAssets::<GpuImage>` for morph
targets, so the plugin is created as `RenderAssetPlugin::<RenderMesh, GpuImage>::default()`.

**Generic Parameters:**
- A
- AFTER

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_render::render_asset::RenderAssets

*Struct*

Stores all GPU representations ([`RenderAsset`])
of [`RenderAsset::SourceAsset`] as long as they exist.

**Generic Parameters:**
- A

**Tuple Struct**: `()`

**Methods:**

- `fn get<impl Into<AssetId<A::SourceAsset>>>(self: &Self, id: impl Trait) -> Option<&A>`
- `fn get_mut<impl Into<AssetId<A::SourceAsset>>>(self: & mut Self, id: impl Trait) -> Option<& mut A>`
- `fn insert<impl Into<AssetId<A::SourceAsset>>>(self: & mut Self, id: impl Trait, value: A) -> Option<A>`
- `fn remove<impl Into<AssetId<A::SourceAsset>>>(self: & mut Self, id: impl Trait) -> Option<A>`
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



## bevy_render::render_asset::extract_render_asset_bytes_per_frame

*Function*

```rust
fn extract_render_asset_bytes_per_frame(bpf: crate::Extract<crate::Res<RenderAssetBytesPerFrame>>, bpf_limiter: bevy_ecs::ResMut<RenderAssetBytesPerFrameLimiter>)
```



## bevy_render::render_asset::prepare_assets

*Function*

This system prepares all assets of the corresponding [`RenderAsset::SourceAsset`] type
which where extracted this frame for the GPU.

```rust
fn prepare_assets<A>(extracted_assets: bevy_ecs::ResMut<ExtractedAssets<A>>, render_assets: bevy_ecs::ResMut<RenderAssets<A>>, prepare_next_frame: bevy_ecs::ResMut<PrepareNextFrameAssets<A>>, param: bevy_ecs::StaticSystemParam<<A as RenderAsset>::Param>, bpf: crate::Res<RenderAssetBytesPerFrameLimiter>)
```



## bevy_render::render_asset::reset_render_asset_bytes_per_frame

*Function*

```rust
fn reset_render_asset_bytes_per_frame(bpf_limiter: bevy_ecs::ResMut<RenderAssetBytesPerFrameLimiter>)
```



