**bevy_render > view > visibility > range**

# Module: view::visibility::range

## Contents

**Structs**

- [`RenderVisibilityRangePlugin`](#rendervisibilityrangeplugin) - A plugin that enables [`RenderVisibilityRanges`]s, which allow entities to be
- [`RenderVisibilityRanges`](#rendervisibilityranges) - Stores information related to [`VisibilityRange`]s in the render world.

**Functions**

- [`extract_visibility_ranges`](#extract_visibility_ranges) - Extracts all [`VisibilityRange`] components from the main world to the
- [`write_render_visibility_ranges`](#write_render_visibility_ranges) - Writes the [`RenderVisibilityRanges`] table to the GPU.

**Constants**

- [`VISIBILITY_RANGES_STORAGE_BUFFER_COUNT`](#visibility_ranges_storage_buffer_count) - We need at least 4 storage buffer bindings available to enable the

---

## bevy_render::view::visibility::range::RenderVisibilityRangePlugin

*Struct*

A plugin that enables [`RenderVisibilityRanges`]s, which allow entities to be
hidden or shown based on distance to the camera.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_render::view::visibility::range::RenderVisibilityRanges

*Struct*

Stores information related to [`VisibilityRange`]s in the render world.

**Methods:**

- `fn lod_index_for_entity(self: &Self, entity: MainEntity) -> Option<NonMaxU16>` - Returns the index in the GPU buffer corresponding to the visible range
- `fn entity_has_crossfading_visibility_ranges(self: &Self, entity: MainEntity) -> bool` - Returns true if the entity has a visibility range and it isn't abrupt:
- `fn buffer(self: &Self) -> &BufferVec<Vec4>` - Returns a reference to the GPU buffer that stores visibility ranges.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_render::view::visibility::range::VISIBILITY_RANGES_STORAGE_BUFFER_COUNT

*Constant*: `u32`

We need at least 4 storage buffer bindings available to enable the
visibility range buffer.

Even though we only use one storage buffer, the first 3 available storage
buffers will go to various light-related buffers. We will grab the fourth
buffer slot.



## bevy_render::view::visibility::range::extract_visibility_ranges

*Function*

Extracts all [`VisibilityRange`] components from the main world to the
render world and inserts them into [`RenderVisibilityRanges`].

```rust
fn extract_visibility_ranges(render_visibility_ranges: bevy_ecs::ResMut<RenderVisibilityRanges>, visibility_ranges_query: crate::Extract<bevy_ecs::Query<(bevy_ecs::entity::Entity, &super::VisibilityRange)>>, changed_ranges_query: crate::Extract<bevy_ecs::Query<bevy_ecs::entity::Entity, bevy_ecs::query::Changed<super::VisibilityRange>>>, removed_visibility_ranges: crate::Extract<bevy_ecs::lifecycle::RemovedComponents<super::VisibilityRange>>)
```



## bevy_render::view::visibility::range::write_render_visibility_ranges

*Function*

Writes the [`RenderVisibilityRanges`] table to the GPU.

```rust
fn write_render_visibility_ranges(render_device: bevy_ecs::Res<crate::RenderDevice>, render_queue: bevy_ecs::Res<crate::RenderQueue>, render_visibility_ranges: bevy_ecs::ResMut<RenderVisibilityRanges>)
```



