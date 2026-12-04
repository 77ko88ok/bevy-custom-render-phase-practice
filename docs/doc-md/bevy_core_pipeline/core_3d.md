**bevy_core_pipeline > core_3d**

# Module: core_3d

## Contents

**Structs**

- [`AlphaMask3d`](#alphamask3d)
- [`Core3dPlugin`](#core3dplugin)
- [`Opaque3d`](#opaque3d) - Opaque 3D [`BinnedPhaseItem`]s.
- [`Opaque3dBatchSetKey`](#opaque3dbatchsetkey) - Information that must be identical in order to place opaque meshes in the
- [`Opaque3dBinKey`](#opaque3dbinkey) - Data that must be identical in order to *batch* phase items together.
- [`Transparent3d`](#transparent3d)

**Enums**

- [`TransparentSortingInfo3d`](#transparentsortinginfo3d) - Information needed to perform a depth sort.

**Functions**

- [`check_msaa`](#check_msaa)
- [`extract_camera_prepass_phase`](#extract_camera_prepass_phase)
- [`extract_core_3d_camera_phases`](#extract_core_3d_camera_phases)
- [`prepare_core_3d_depth_textures`](#prepare_core_3d_depth_textures)
- [`prepare_prepass_textures`](#prepare_prepass_textures)

**Constants**

- [`CORE_3D_DEPTH_FORMAT`](#core_3d_depth_format)
- [`DEPTH_PREPASS_TEXTURE_SUPPORTED`](#depth_prepass_texture_supported) - True if multisampled depth textures are supported on this platform.

---

## bevy_core_pipeline::core_3d::AlphaMask3d

*Struct*

**Fields:**
- `batch_set_key: crate::OpaqueNoLightmap3dBatchSetKey` - Determines which objects can be placed into a *batch set*.
- `bin_key: crate::OpaqueNoLightmap3dBinKey` - The key, which determines which can be batched.
- `representative_entity: (Entity, bevy_render::MainEntity)`
- `batch_range: core::ops::Range<u32>`
- `extra_index: bevy_render::PhaseItemExtraIndex`

**Trait Implementations:**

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
- **BinnedPhaseItem**
  - `fn new(batch_set_key: <Self as >::BatchSetKey, bin_key: <Self as >::BinKey, representative_entity: (Entity, MainEntity), batch_range: Range<u32>, extra_index: PhaseItemExtraIndex) -> Self`



## bevy_core_pipeline::core_3d::CORE_3D_DEPTH_FORMAT

*Constant*: `bevy_render::TextureFormat`



## bevy_core_pipeline::core_3d::Core3dPlugin

*Struct*

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_core_pipeline::core_3d::DEPTH_PREPASS_TEXTURE_SUPPORTED

*Constant*: `bool`

True if multisampled depth textures are supported on this platform.

WebGL 2:
- doesn't support `copy_texture_to_texture` for depth textures yet, thus it doesn't support `DepthPrepass`.
- doesn't support creating multisampled textures if they are not pure `RENDER_ATTACHMENT`,
  so it doesn't support Msaa when reading `ViewDepthStencilTexture`.
- shadow sampler `texture_depth_2d` doesn't support sampling, only supports comparison.

To read depth texture on WebGL 2, we can only use `ViewDepthStencilTexture` with `Msaa::Off` and bind depth texture as unfilterable `texture_2d<f32>`.
Therefore we disable depth of field and screen space reflections entirely on WebGL 2.



## bevy_core_pipeline::core_3d::Opaque3d

*Struct*

Opaque 3D [`BinnedPhaseItem`]s.

**Fields:**
- `batch_set_key: Opaque3dBatchSetKey` - Determines which objects can be placed into a *batch set*.
- `bin_key: Opaque3dBinKey` - The key, which determines which can be batched.
- `representative_entity: (Entity, bevy_render::MainEntity)` - An entity from which data will be fetched, including the mesh if
- `batch_range: core::ops::Range<u32>` - The ranges of instances.
- `extra_index: bevy_render::PhaseItemExtraIndex` - An extra index, which is either a dynamic offset or an index in the

**Trait Implementations:**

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
- **BinnedPhaseItem**
  - `fn new(batch_set_key: <Self as >::BatchSetKey, bin_key: <Self as >::BinKey, representative_entity: (Entity, MainEntity), batch_range: Range<u32>, extra_index: PhaseItemExtraIndex) -> Self`



## bevy_core_pipeline::core_3d::Opaque3dBatchSetKey

*Struct*

Information that must be identical in order to place opaque meshes in the
same *batch set*.

A batch set is a set of batches that can be multi-drawn together, if
multi-draw is in use.

**Fields:**
- `pipeline: bevy_render::CachedRenderPipelineId` - The identifier of the render pipeline.
- `draw_function: bevy_render::DrawFunctionId` - The function used to draw.
- `material_bind_group_index: Option<u32>` - The ID of a bind group specific to the material instance.
- `slabs: bevy_render::mesh::allocator::MeshSlabs` - The IDs of the slabs of GPU memory in the mesh allocator that contain
- `lightmap_slab: Option<nonmax::NonMaxU32>` - Index of the slab that the lightmap resides in, if a lightmap is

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
- **PhaseItemBatchSetKey**
  - `fn indexed(self: &Self) -> bool`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## bevy_core_pipeline::core_3d::Opaque3dBinKey

*Struct*

Data that must be identical in order to *batch* phase items together.

Note that a *batch set* (if multi-draw is in use) contains multiple batches.

**Fields:**
- `asset_id: bevy_asset::UntypedAssetId` - The asset that this phase item is associated with.

**Traits:** Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## bevy_core_pipeline::core_3d::Transparent3d

*Struct*

**Fields:**
- `sorting_info: TransparentSortingInfo3d`
- `distance: f32`
- `pipeline: bevy_render::CachedRenderPipelineId`
- `entity: (Entity, bevy_render::MainEntity)`
- `draw_function: bevy_render::DrawFunctionId`
- `batch_range: core::ops::Range<u32>`
- `extra_index: bevy_render::PhaseItemExtraIndex`
- `indexed: bool` - Whether the mesh in question is indexed (uses an index buffer in

**Trait Implementations:**

- **PhaseItem**
  - `fn entity(self: &Self) -> Entity`
  - `fn main_entity(self: &Self) -> MainEntity`
  - `fn draw_function(self: &Self) -> DrawFunctionId`
  - `fn batch_range(self: &Self) -> &Range<u32>`
  - `fn batch_range_mut(self: & mut Self) -> & mut Range<u32>`
  - `fn extra_index(self: &Self) -> PhaseItemExtraIndex`
  - `fn batch_range_and_extra_index_mut(self: & mut Self) -> (& mut Range<u32>, & mut PhaseItemExtraIndex)`
- **SortedPhaseItem**
  - `fn sort_key(self: &Self) -> <Self as >::SortKey`
  - `fn sort(items: & mut IndexMap<(Entity, MainEntity), Transparent3d, EntityHash>)`
  - `fn recalculate_sort_keys(items: & mut IndexMap<(Entity, MainEntity), Self, EntityHash>, view: &ExtractedView)`
  - `fn indexed(self: &Self) -> bool`
- **CachedRenderPipelinePhaseItem**
  - `fn cached_pipeline(self: &Self) -> CachedRenderPipelineId`



## bevy_core_pipeline::core_3d::TransparentSortingInfo3d

*Enum*

Information needed to perform a depth sort.

**Variants:**
- `AlwaysOnTop` - No information is needed because this object should always appear on top
- `Sorted{ mesh_center: bevy_math::Vec3, depth_bias: f32 }` - Information needed to sort the object based on distance to the view.

**Methods:**

- `fn sort_distance(self: &Self, rangefinder: &ViewRangefinder3d) -> f32` - Calculates the value used for distance sorting for an item.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_core_pipeline::core_3d::check_msaa

*Function*

```rust
fn check_msaa(deferred_views: Query<& mut bevy_render::prelude::Msaa, (With<bevy_camera::Camera>, With<crate::DeferredPrepass>)>)
```



## bevy_core_pipeline::core_3d::extract_camera_prepass_phase

*Function*

```rust
fn extract_camera_prepass_phase(commands: Commands, opaque_3d_prepass_phases: ResMut<bevy_render::ViewBinnedRenderPhases<crate::Opaque3dPrepass>>, alpha_mask_3d_prepass_phases: ResMut<bevy_render::ViewBinnedRenderPhases<crate::AlphaMask3dPrepass>>, opaque_3d_deferred_phases: ResMut<bevy_render::ViewBinnedRenderPhases<crate::Opaque3dDeferred>>, alpha_mask_3d_deferred_phases: ResMut<bevy_render::ViewBinnedRenderPhases<crate::AlphaMask3dDeferred>>, cameras_3d: bevy_render::Extract<Query<(Entity, bevy_render::RenderEntity, &bevy_camera::Camera, Has<bevy_render::NoIndirectDrawing>, Has<crate::DepthPrepass>, Has<crate::NormalPrepass>, Has<crate::MotionVectorPrepass>, Has<crate::DeferredPrepass>, Has<crate::DepthPrepassDoubleBuffer>, Has<crate::DeferredPrepassDoubleBuffer>), With<bevy_camera::Camera3d>>>, live_entities: Local<bevy_platform::collections::HashSet<bevy_render::RetainedViewEntity>>, gpu_preprocessing_support: Res<bevy_render::GpuPreprocessingSupport>)
```



## bevy_core_pipeline::core_3d::extract_core_3d_camera_phases

*Function*

```rust
fn extract_core_3d_camera_phases(opaque_3d_phases: ResMut<bevy_render::ViewBinnedRenderPhases<Opaque3d>>, alpha_mask_3d_phases: ResMut<bevy_render::ViewBinnedRenderPhases<AlphaMask3d>>, transparent_3d_phases: ResMut<bevy_render::ViewSortedRenderPhases<Transparent3d>>, cameras_3d: bevy_render::Extract<Query<(Entity, &bevy_camera::Camera, Has<bevy_render::NoIndirectDrawing>), With<bevy_camera::Camera3d>>>, live_entities: Local<bevy_platform::collections::HashSet<bevy_render::RetainedViewEntity>>, gpu_preprocessing_support: Res<bevy_render::GpuPreprocessingSupport>)
```



## bevy_core_pipeline::core_3d::prepare_core_3d_depth_textures

*Function*

```rust
fn prepare_core_3d_depth_textures(commands: Commands, texture_cache: ResMut<bevy_render::TextureCache>, render_device: Res<bevy_render::RenderDevice>, views_3d: Query<(Entity, &bevy_render::camera::ExtractedCamera, Option<&crate::DepthPrepass>, &bevy_camera::Camera3d, &bevy_render::prelude::Msaa)>)
```



## bevy_core_pipeline::core_3d::prepare_prepass_textures

*Function*

```rust
fn prepare_prepass_textures(commands: Commands, texture_cache: ResMut<bevy_render::TextureCache>, render_device: Res<bevy_render::RenderDevice>, render_adapter: Res<bevy_render::RenderAdapter>, frame_count: Res<bevy_diagnostic::FrameCount>, opaque_3d_prepass_phases: Res<bevy_render::ViewBinnedRenderPhases<crate::Opaque3dPrepass>>, alpha_mask_3d_prepass_phases: Res<bevy_render::ViewBinnedRenderPhases<crate::AlphaMask3dPrepass>>, opaque_3d_deferred_phases: Res<bevy_render::ViewBinnedRenderPhases<crate::Opaque3dDeferred>>, alpha_mask_3d_deferred_phases: Res<bevy_render::ViewBinnedRenderPhases<crate::AlphaMask3dDeferred>>, views_3d: Query<(Entity, &bevy_render::camera::ExtractedCamera, &bevy_render::ExtractedView, &bevy_render::prelude::Msaa, Has<crate::DepthPrepass>, Has<crate::NormalPrepass>, Has<crate::MotionVectorPrepass>, Has<crate::DeferredPrepass>, Has<crate::DepthPrepassDoubleBuffer>, Has<crate::DeferredPrepassDoubleBuffer>)>)
```



