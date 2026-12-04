**bevy_core_pipeline > skybox**

# Module: skybox

## Contents

**Structs**

- [`SkyboxBindGroup`](#skyboxbindgroup)
- [`SkyboxPipelineId`](#skyboxpipelineid)
- [`SkyboxPlugin`](#skyboxplugin)
- [`SkyboxUniforms`](#skyboxuniforms)

**Functions**

- [`extract_skybox`](#extract_skybox)

---

## bevy_core_pipeline::skybox::SkyboxBindGroup

*Struct*

**Tuple Struct**: `((BindGroup, u32))`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_core_pipeline::skybox::SkyboxPipelineId

*Struct*

**Tuple Struct**: `(CachedRenderPipelineId)`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_core_pipeline::skybox::SkyboxPlugin

*Struct*

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_core_pipeline::skybox::SkyboxUniforms

*Struct*

**Traits:** ShaderSize

**Trait Implementations:**

- **CreateFrom**
  - `fn create_from<B>(reader: & mut bevy_render::render_resource::encase::private::Reader<B>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut bevy_render::render_resource::encase::private::Writer<B>)`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut bevy_render::render_resource::encase::private::Reader<B>)`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`



## bevy_core_pipeline::skybox::extract_skybox

*Function*

```rust
fn extract_skybox(commands: bevy_ecs::Commands, previous_len: bevy_ecs::Local<usize>, query: bevy_render::Extract<bevy_ecs::Query<(bevy_render::sync_world::RenderEntity, &bevy_light::Skybox, Option<&bevy_camera::Exposure>)>>)
```



