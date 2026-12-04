**bevy_core_pipeline > fullscreen_vertex_shader**

# Module: fullscreen_vertex_shader

## Contents

**Structs**

- [`FullscreenShader`](#fullscreenshader) - A shader that renders to the whole screen. Useful for post-processing.

---

## bevy_core_pipeline::fullscreen_vertex_shader::FullscreenShader

*Struct*

A shader that renders to the whole screen. Useful for post-processing.

**Tuple Struct**: `()`

**Methods:**

- `fn shader(self: &Self) -> Handle<Shader>` - Gets the raw shader handle.
- `fn to_vertex_state(self: &Self) -> VertexState` - Creates a [`VertexState`] that uses the [`FullscreenShader`] to output a

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromWorld**
  - `fn from_world(world: & mut bevy_ecs::world::World) -> Self`



