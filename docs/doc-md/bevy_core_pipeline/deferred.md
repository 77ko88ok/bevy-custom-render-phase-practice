**bevy_core_pipeline > deferred**

# Module: deferred

## Contents

**Modules**

- [`copy_lighting_id`](#copy_lighting_id)
- [`node`](#node)

**Structs**

- [`AlphaMask3dDeferred`](#alphamask3ddeferred) - Alpha mask phase of the 3D Deferred pass.
- [`Opaque3dDeferred`](#opaque3ddeferred) - Opaque phase of the 3D Deferred pass.

**Constants**

- [`DEFERRED_LIGHTING_PASS_ID_DEPTH_FORMAT`](#deferred_lighting_pass_id_depth_format)
- [`DEFERRED_LIGHTING_PASS_ID_FORMAT`](#deferred_lighting_pass_id_format)
- [`DEFERRED_PREPASS_FORMAT`](#deferred_prepass_format)

---

## bevy_core_pipeline::deferred::AlphaMask3dDeferred

*Struct*

Alpha mask phase of the 3D Deferred pass.

Sorted by pipeline, then by mesh to improve batching.

Used to render all meshes with a material with an alpha mask.

**Fields:**
- `batch_set_key: crate::prepass::OpaqueNoLightmap3dBatchSetKey` - Determines which objects can be placed into a *batch set*.
- `bin_key: crate::prepass::OpaqueNoLightmap3dBinKey` - Information that separates items into bins.
- `representative_entity: (Entity, bevy_render::sync_world::MainEntity)`
- `batch_range: core::ops::Range<u32>`
- `extra_index: bevy_render::PhaseItemExtraIndex`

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



## bevy_core_pipeline::deferred::DEFERRED_LIGHTING_PASS_ID_DEPTH_FORMAT

*Constant*: `bevy_render::TextureFormat`



## bevy_core_pipeline::deferred::DEFERRED_LIGHTING_PASS_ID_FORMAT

*Constant*: `bevy_render::TextureFormat`



## bevy_core_pipeline::deferred::DEFERRED_PREPASS_FORMAT

*Constant*: `bevy_render::TextureFormat`



## bevy_core_pipeline::deferred::Opaque3dDeferred

*Struct*

Opaque phase of the 3D Deferred pass.

Sorted by pipeline, then by mesh to improve batching.

Used to render all 3D meshes with materials that have no transparency.

**Fields:**
- `batch_set_key: crate::prepass::OpaqueNoLightmap3dBatchSetKey` - Determines which objects can be placed into a *batch set*.
- `bin_key: crate::prepass::OpaqueNoLightmap3dBinKey` - Information that separates items into bins.
- `representative_entity: (Entity, bevy_render::sync_world::MainEntity)`
- `batch_range: core::ops::Range<u32>`
- `extra_index: bevy_render::PhaseItemExtraIndex`

**Traits:** Eq

**Trait Implementations:**

- **CachedRenderPipelinePhaseItem**
  - `fn cached_pipeline(self: &Self) -> CachedRenderPipelineId`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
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



## Module: copy_lighting_id



## Module: node



