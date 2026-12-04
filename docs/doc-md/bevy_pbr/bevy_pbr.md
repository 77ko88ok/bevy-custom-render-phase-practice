**bevy_pbr**

# Module: bevy_pbr

## Contents

**Modules**

- [`contact_shadows`](#contact_shadows) - Contact shadows implemented via screenspace raymarching.
- [`decal`](#decal) - Decal rendering.
- [`deferred`](#deferred)
- [`diagnostic`](#diagnostic)
- [`gltf`](#gltf)
- [`prelude`](#prelude) - The PBR prelude.
- [`wireframe`](#wireframe)

**Structs**

- [`AreaLightLuts`](#arealightluts) - LTC (Linearly Transformed Cosines) LUT textures for area light shading.
- [`Bluenoise`](#bluenoise) - A resource that stores the spatio-temporal blue noise texture.
- [`DfgLut`](#dfglut) - The split-sum approximation LUT (`F_AB`) indexed by (`NdotV`, `perceptual_roughness`).
- [`PbrPlugin`](#pbrplugin) - Sets up the entire PBR infrastructure of bevy.

**Functions**

- [`area_light_luts_placeholder`](#area_light_luts_placeholder)
- [`stbn_placeholder`](#stbn_placeholder)

---

## bevy_pbr::AreaLightLuts

*Struct*

LTC (Linearly Transformed Cosines) LUT textures for area light shading.

It is a texture array containing 2 LUT textures:
The first entry encodes the 4 non-trivial elements of the inverse GGX LTC matrix.
The second entry encodes amplitude and Fresnel-related weights.

[LUT source and fitting code](https://github.com/selfshadow/ltc_code/blob/master/fit/results)

**Fields:**
- `image: bevy_asset::Handle<bevy_image::Image>`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::Bluenoise

*Struct*

A resource that stores the spatio-temporal blue noise texture.

**Fields:**
- `texture: bevy_asset::Handle<bevy_image::Image>` - Texture handle for spatio-temporal blue noise

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::DfgLut

*Struct*

The split-sum approximation LUT (`F_AB`) indexed by (`NdotV`, `perceptual_roughness`).

**Fields:**
- `texture: bevy_asset::Handle<bevy_image::Image>`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::PbrPlugin

*Struct*

Sets up the entire PBR infrastructure of bevy.

**Fields:**
- `prepass_enabled: bool` - Controls if the prepass is enabled for the [`StandardMaterial`].
- `add_default_deferred_lighting_plugin: bool` - Controls if [`DeferredPbrLightingPlugin`] is added.
- `use_gpu_instance_buffer_builder: bool` - Controls if GPU [`MeshUniform`] building is enabled.
- `debug_flags: bevy_render::RenderDebugFlags` - Debugging flags that can optionally be set when constructing the renderer.
- `gltf_enable_standard_materials: bool` - Builds and inserts `StandardMaterial` when loading glTF files

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
  - `fn finish(self: &Self, app: & mut App)`



## bevy_pbr::area_light_luts_placeholder

*Function*

```rust
fn area_light_luts_placeholder() -> bevy_image::Image
```



## Module: contact_shadows

Contact shadows implemented via screenspace raymarching.



## Module: decal

Decal rendering.

Decals are a material that render on top of the surface that they're placed above.
They can be used to render signs, paint, snow, impact craters, and other effects on top of surfaces.



## Module: deferred



## Module: diagnostic



## Module: gltf



## Module: prelude

The PBR prelude.

This includes the most common types in this crate, re-exported for your convenience.



## bevy_pbr::stbn_placeholder

*Function*

```rust
fn stbn_placeholder() -> bevy_image::Image
```



## Module: wireframe



