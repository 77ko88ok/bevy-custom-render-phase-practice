**bevy_core_pipeline > core_2d**

# Module: core_2d

## Contents

**Structs**

- [`AlphaMask2d`](#alphamask2d) - Alpha mask 2D [`BinnedPhaseItem`]s.
- [`AlphaMask2dBinKey`](#alphamask2dbinkey) - Data that must be identical in order to batch phase items together.
- [`BatchSetKey2d`](#batchsetkey2d) - 2D meshes aren't currently multi-drawn together, so this batch set key only
- [`Core2dPlugin`](#core2dplugin)
- [`Opaque2d`](#opaque2d) - Opaque 2D [`BinnedPhaseItem`]s.
- [`Opaque2dBinKey`](#opaque2dbinkey) - Data that must be identical in order to batch phase items together.
- [`Transparent2d`](#transparent2d) - Transparent 2D [`SortedPhaseItem`]s.

**Functions**

- [`extract_core_2d_camera_phases`](#extract_core_2d_camera_phases)
- [`prepare_core_2d_depth_textures`](#prepare_core_2d_depth_textures)

**Constants**

- [`CORE_2D_DEPTH_FORMAT`](#core_2d_depth_format)

---

## bevy_core_pipeline::core_2d::AlphaMask2d

*Struct*

Alpha mask 2D [`BinnedPhaseItem`]s.

**Fields:**
- `batch_set_key: BatchSetKey2d` - Determines which objects can be placed into a *batch set*.
- `bin_key: AlphaMask2dBinKey` - The key, which determines which can be batched.
- `representative_entity: (Entity, bevy_render::sync_world::MainEntity)` - An entity from which data will be fetched, including the mesh if
- `batch_range: core::ops::Range<u32>` - The ranges of instances.
- `extra_index: bevy_render::PhaseItemExtraIndex` - An extra index, which is either a dynamic offset or an index in the

**Trait Implementations:**

- **BinnedPhaseItem**
  - `fn new(batch_set_key: <Self as >::BatchSetKey, bin_key: <Self as >::BinKey, representative_entity: (Entity, MainEntity), batch_range: Range<u32>, extra_index: PhaseItemExtraIndex) -> Self`
- **PhaseItem**
  - `fn entity(self: &Self) -> Entity`
  - `fn main_entity(self: &Self) -> MainEntity`
  - `fn draw_function(self: &Self) -> DrawFunctionId`
  - `fn batch_range(self: &Self) -> &Range<u32>`
  - `fn batch_range_mut(self: & mut Self) -> & mut Range<u32>`
  - `fn extra_index(self: &Self) -> PhaseItemExtraIndex`
  - `fn batch_range_and_extra_index_mut(self: & mut Self) -> (& mut Range<u32>, & mut PhaseItemExtraIndex)`
- **CachedRenderPipelinePhaseItem**
  - `fn cached_pipeline(self: &Self) -> CachedRenderPipelineId`



## bevy_core_pipeline::core_2d::AlphaMask2dBinKey

*Struct*

Data that must be identical in order to batch phase items together.

**Fields:**
- `pipeline: bevy_render::CachedRenderPipelineId` - The identifier of the render pipeline.
- `draw_function: bevy_render::DrawFunctionId` - The function used to draw.
- `asset_id: bevy_asset::UntypedAssetId` - The asset that this phase item is associated with.
- `material_bind_group_index: Option<u32>` - The index of a bind group specific to the material.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## bevy_core_pipeline::core_2d::BatchSetKey2d

*Struct*

2D meshes aren't currently multi-drawn together, so this batch set key only
stores whether the mesh is indexed.

**Fields:**
- `indexed: bool` - True if the mesh is indexed.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PhaseItemBatchSetKey**
  - `fn indexed(self: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_core_pipeline::core_2d::CORE_2D_DEPTH_FORMAT

*Constant*: `bevy_render::TextureFormat`



## bevy_core_pipeline::core_2d::Core2dPlugin

*Struct*

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_core_pipeline::core_2d::Opaque2d

*Struct*

Opaque 2D [`BinnedPhaseItem`]s.

**Fields:**
- `batch_set_key: BatchSetKey2d` - Determines which objects can be placed into a *batch set*.
- `bin_key: Opaque2dBinKey` - The key, which determines which can be batched.
- `representative_entity: (Entity, bevy_render::sync_world::MainEntity)` - An entity from which data will be fetched, including the mesh if
- `batch_range: core::ops::Range<u32>` - The ranges of instances.
- `extra_index: bevy_render::PhaseItemExtraIndex` - An extra index, which is either a dynamic offset or an index in the

**Trait Implementations:**

- **BinnedPhaseItem**
  - `fn new(batch_set_key: <Self as >::BatchSetKey, bin_key: <Self as >::BinKey, representative_entity: (Entity, MainEntity), batch_range: Range<u32>, extra_index: PhaseItemExtraIndex) -> Self`
- **CachedRenderPipelinePhaseItem**
  - `fn cached_pipeline(self: &Self) -> CachedRenderPipelineId`
- **PhaseItem**
  - `fn entity(self: &Self) -> Entity`
  - `fn main_entity(self: &Self) -> MainEntity`
  - `fn draw_function(self: &Self) -> DrawFunctionId`
  - `fn batch_range(self: &Self) -> &Range<u32>`
  - `fn batch_range_mut(self: & mut Self) -> & mut Range<u32>`
  - `fn extra_index(self: &Self) -> PhaseItemExtraIndex`
  - `fn batch_range_and_extra_index_mut(self: & mut Self) -> (& mut Range<u32>, & mut PhaseItemExtraIndex)`



## bevy_core_pipeline::core_2d::Opaque2dBinKey

*Struct*

Data that must be identical in order to batch phase items together.

**Fields:**
- `pipeline: bevy_render::CachedRenderPipelineId` - The identifier of the render pipeline.
- `draw_function: bevy_render::DrawFunctionId` - The function used to draw.
- `asset_id: bevy_asset::UntypedAssetId` - The asset that this phase item is associated with.
- `material_bind_group_index: Option<u32>` - The index of a bind group specific to the material.

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_core_pipeline::core_2d::Transparent2d

*Struct*

Transparent 2D [`SortedPhaseItem`]s.

**Fields:**
- `sort_key: bevy_math::FloatOrd`
- `entity: (Entity, bevy_render::sync_world::MainEntity)`
- `pipeline: bevy_render::CachedRenderPipelineId`
- `draw_function: bevy_render::DrawFunctionId`
- `batch_range: core::ops::Range<u32>`
- `extracted_index: usize`
- `extra_index: bevy_render::PhaseItemExtraIndex`
- `indexed: bool` - Whether the mesh in question is indexed (uses an index buffer in

**Trait Implementations:**

- **SortedPhaseItem**
  - `fn sort_key(self: &Self) -> <Self as >::SortKey`
  - `fn sort(items: & mut IndexMap<(Entity, MainEntity), Transparent2d, EntityHash>)`
  - `fn recalculate_sort_keys(_: & mut IndexMap<(Entity, MainEntity), Self, EntityHash>, _: &ExtractedView)`
  - `fn indexed(self: &Self) -> bool`
- **CachedRenderPipelinePhaseItem**
  - `fn cached_pipeline(self: &Self) -> CachedRenderPipelineId`
- **PhaseItem**
  - `fn entity(self: &Self) -> Entity`
  - `fn main_entity(self: &Self) -> MainEntity`
  - `fn draw_function(self: &Self) -> DrawFunctionId`
  - `fn batch_range(self: &Self) -> &Range<u32>`
  - `fn batch_range_mut(self: & mut Self) -> & mut Range<u32>`
  - `fn extra_index(self: &Self) -> PhaseItemExtraIndex`
  - `fn batch_range_and_extra_index_mut(self: & mut Self) -> (& mut Range<u32>, & mut PhaseItemExtraIndex)`



## bevy_core_pipeline::core_2d::extract_core_2d_camera_phases

*Function*

```rust
fn extract_core_2d_camera_phases(transparent_2d_phases: ResMut<bevy_render::ViewSortedRenderPhases<Transparent2d>>, opaque_2d_phases: ResMut<bevy_render::ViewBinnedRenderPhases<Opaque2d>>, alpha_mask_2d_phases: ResMut<bevy_render::ViewBinnedRenderPhases<AlphaMask2d>>, cameras_2d: bevy_render::Extract<Query<(Entity, &bevy_camera::Camera), With<bevy_camera::Camera2d>>>, live_entities: Local<bevy_platform::collections::HashSet<bevy_render::RetainedViewEntity>>)
```



## bevy_core_pipeline::core_2d::prepare_core_2d_depth_textures

*Function*

```rust
fn prepare_core_2d_depth_textures(commands: Commands, texture_cache: ResMut<bevy_render::texture::TextureCache>, render_device: Res<bevy_render::renderer::RenderDevice>, transparent_2d_phases: Res<bevy_render::ViewSortedRenderPhases<Transparent2d>>, opaque_2d_phases: Res<bevy_render::ViewBinnedRenderPhases<Opaque2d>>, views_2d: Query<(Entity, &bevy_render::camera::ExtractedCamera, &bevy_render::ExtractedView, &bevy_render::Msaa), (With<bevy_camera::Camera2d>)>)
```



