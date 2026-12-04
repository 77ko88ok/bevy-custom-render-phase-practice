**bevy_pbr > atmosphere > resources**

# Module: atmosphere::resources

## Contents

**Structs**

- [`AtmosphereBuffer`](#atmospherebuffer)
- [`AtmosphereSampler`](#atmospheresampler)
- [`AtmosphereTextures`](#atmospheretextures)
- [`AtmosphereTransform`](#atmospheretransform) - Transforms between world space and atmosphere space.
- [`AtmosphereTransforms`](#atmospheretransforms)
- [`AtmosphereTransformsOffset`](#atmospheretransformsoffset)
- [`GpuAtmosphere`](#gpuatmosphere) - The shader-uniform representation of an Atmosphere.

**Functions**

- [`prepare_atmosphere_uniforms`](#prepare_atmosphere_uniforms)

---

## bevy_pbr::atmosphere::resources::AtmosphereBuffer

*Struct*

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::atmosphere::resources::AtmosphereSampler

*Struct*

**Tuple Struct**: `()`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **FromWorld**
  - `fn from_world(world: & mut World) -> Self`



## bevy_pbr::atmosphere::resources::AtmosphereTextures

*Struct*

**Fields:**
- `transmittance_lut: bevy_render::CachedTexture`
- `multiscattering_lut: bevy_render::CachedTexture`
- `sky_view_lut: bevy_render::CachedTexture`
- `aerial_view_lut: bevy_render::CachedTexture`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::atmosphere::resources::AtmosphereTransform

*Struct*

Transforms between world space and atmosphere space.

Up is the local planet surface normal, so the horizon stays along the x-z
plane for horizon-detail parameterization. Back is chosen from a constant
world-horizontal direction such as `Vec3A::NEG_Z`, then projected orthogonal
to up. It may drift slightly from world-horizontal but stays camera-independent.

**Traits:** ShaderSize

**Trait Implementations:**

- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut bevy_render::render_resource::encase::private::Reader<B>) -> Self`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut bevy_render::render_resource::encase::private::Writer<B>)`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut bevy_render::render_resource::encase::private::Reader<B>)`



## bevy_pbr::atmosphere::resources::AtmosphereTransforms

*Struct*

**Methods:**

- `fn uniforms(self: &Self) -> &DynamicUniformBuffer<AtmosphereTransform>`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_pbr::atmosphere::resources::AtmosphereTransformsOffset

*Struct*

**Methods:**

- `fn index(self: &Self) -> u32`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::atmosphere::resources::GpuAtmosphere

*Struct*

The shader-uniform representation of an Atmosphere.

**Fields:**
- `ground_albedo: bevy_math::Vec3`
- `inner_radius: f32`
- `outer_radius: f32`
- `world_to_atmosphere: bevy_math::Mat4`

**Traits:** ShaderSize

**Trait Implementations:**

- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut bevy_render::render_resource::encase::private::Reader<B>) -> Self`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut bevy_render::render_resource::encase::private::Writer<B>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut bevy_render::render_resource::encase::private::Reader<B>)`



## bevy_pbr::atmosphere::resources::prepare_atmosphere_uniforms

*Function*

```rust
fn prepare_atmosphere_uniforms(commands: bevy_ecs::Commands, atmospheres: bevy_ecs::Query<(bevy_ecs::entity::Entity, &crate::ExtractedAtmosphere)>) -> Result<(), bevy_ecs::error::BevyError>
```



