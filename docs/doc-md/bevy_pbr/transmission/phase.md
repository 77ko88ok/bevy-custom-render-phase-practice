**bevy_pbr > transmission > phase**

# Module: transmission::phase

## Contents

**Structs**

- [`Transmissive3d`](#transmissive3d)

---

## bevy_pbr::transmission::phase::Transmissive3d

*Struct*

**Fields:**
- `sorting_info: bevy_core_pipeline::core_3d::TransparentSortingInfo3d`
- `distance: f32`
- `pipeline: bevy_material::descriptor::CachedRenderPipelineId`
- `entity: (bevy_ecs::Entity, bevy_render::sync_world::MainEntity)`
- `draw_function: bevy_material::labels::DrawFunctionId`
- `batch_range: core::ops::Range<u32>`
- `extra_index: bevy_render::PhaseItemExtraIndex`
- `indexed: bool` - Whether the mesh in question is indexed (uses an index buffer in

**Trait Implementations:**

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
- **SortedPhaseItem**
  - `fn sort_key(self: &Self) -> <Self as >::SortKey`
  - `fn sort(items: & mut IndexMap<(Entity, MainEntity), Transmissive3d, EntityHash>)`
  - `fn recalculate_sort_keys(items: & mut IndexMap<(Entity, MainEntity), Self, EntityHash>, view: &ExtractedView)`
  - `fn indexed(self: &Self) -> bool`



