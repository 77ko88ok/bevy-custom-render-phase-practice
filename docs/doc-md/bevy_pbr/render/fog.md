**bevy_pbr > render > fog**

# Module: render::fog

## Contents

**Structs**

- [`FogMeta`](#fogmeta) - Metadata for fog
- [`FogPlugin`](#fogplugin) - A plugin that consolidates fog extraction, preparation and related resources/assets
- [`GpuFog`](#gpufog) - The GPU-side representation of the fog configuration that's sent as a uniform to the shader
- [`ViewFogUniformOffset`](#viewfoguniformoffset) - Inserted on each `Entity` with an `ExtractedView` to keep track of its offset

**Functions**

- [`prepare_fog`](#prepare_fog) - Prepares fog metadata and writes the fog-related uniform buffers to the GPU

---

## bevy_pbr::render::fog::FogMeta

*Struct*

Metadata for fog

**Fields:**
- `gpu_fogs: bevy_render::DynamicUniformBuffer<GpuFog>`

**Traits:** Resource

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::render::fog::FogPlugin

*Struct*

A plugin that consolidates fog extraction, preparation and related resources/assets

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_pbr::render::fog::GpuFog

*Struct*

The GPU-side representation of the fog configuration that's sent as a uniform to the shader

**Traits:** Copy, ShaderSize

**Trait Implementations:**

- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut bevy_render::render_resource::encase::private::Writer<B>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut bevy_render::render_resource::encase::private::Reader<B>)`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut bevy_render::render_resource::encase::private::Reader<B>) -> Self`
- **Default**
  - `fn default() -> Self`



## bevy_pbr::render::fog::ViewFogUniformOffset

*Struct*

Inserted on each `Entity` with an `ExtractedView` to keep track of its offset
in the `gpu_fogs` `DynamicUniformBuffer` within `FogMeta`

**Fields:**
- `offset: u32`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::render::fog::prepare_fog

*Function*

Prepares fog metadata and writes the fog-related uniform buffers to the GPU

```rust
fn prepare_fog(commands: Commands, render_device: Res<bevy_render::RenderDevice>, render_queue: Res<bevy_render::RenderQueue>, fog_meta: ResMut<FogMeta>, views: Query<(Entity, &crate::DistanceFog), With<bevy_render::view::ExtractedView>>)
```



