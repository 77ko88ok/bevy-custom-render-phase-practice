**bevy_core_pipeline > fullscreen_material**

# Module: fullscreen_material

## Contents

**Structs**

- [`FullscreenMaterialBindGroup`](#fullscreenmaterialbindgroup) - Holds the bind groups for both main textures
- [`FullscreenMaterialPipeline`](#fullscreenmaterialpipeline)
- [`FullscreenMaterialPipelineId`](#fullscreenmaterialpipelineid)
- [`FullscreenMaterialPlugin`](#fullscreenmaterialplugin)

**Functions**

- [`fullscreen_material_system`](#fullscreen_material_system)

**Traits**

- [`FullscreenMaterial`](#fullscreenmaterial) - A trait to define a material that will render to the entire screen using a fullscreen triangle.

---

## bevy_core_pipeline::fullscreen_material::FullscreenMaterial

*Trait*

A trait to define a material that will render to the entire screen using a fullscreen triangle.

**Methods:**

- `fragment_shader`: The shader that will run on the entire screen using a fullscreen triangle.
- `schedule`: The schedule this effect runs in.
- `schedule_configs`: Configures this effect's system set and system order.



## bevy_core_pipeline::fullscreen_material::FullscreenMaterialBindGroup

*Struct*

Holds the bind groups for both main textures

We can't know ahead of time which one is the source or destination so we create a bind group
for both

**Generic Parameters:**
- T

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_core_pipeline::fullscreen_material::FullscreenMaterialPipeline

*Struct*

**Generic Parameters:**
- T

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_core_pipeline::fullscreen_material::FullscreenMaterialPipelineId

*Struct*

**Generic Parameters:**
- T

**Tuple Struct**: `(bevy_render::CachedRenderPipelineId)`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_core_pipeline::fullscreen_material::FullscreenMaterialPlugin

*Struct*

**Generic Parameters:**
- T

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_core_pipeline::fullscreen_material::fullscreen_material_system

*Function*

```rust
fn fullscreen_material_system<T>(view: bevy_render::ViewQuery<(&bevy_render::ViewTarget, &bevy_render::DynamicUniformIndex<T>, &FullscreenMaterialBindGroup<T>, &FullscreenMaterialPipelineId<T>)>, pipeline_cache: bevy_ecs::Res<bevy_render::PipelineCache>, ctx: bevy_render::RenderContext, pass_label: bevy_ecs::Local<String>)
```



