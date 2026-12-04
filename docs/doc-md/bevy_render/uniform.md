**bevy_render > uniform**

# Module: uniform

## Contents

**Structs**

- [`ComponentUniforms`](#componentuniforms) - Stores all uniforms of the component type.
- [`DynamicUniformIndex`](#dynamicuniformindex) - Stores the index of a uniform inside of [`ComponentUniforms`].
- [`UniformComponentPlugin`](#uniformcomponentplugin) - This plugin prepares the components of the corresponding type for the GPU

---

## bevy_render::uniform::ComponentUniforms

*Struct*

Stores all uniforms of the component type.

**Generic Parameters:**
- C

**Methods:**

- `fn uniforms(self: &Self) -> &DynamicUniformBuffer<C>`

**Traits:** Resource

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_render::uniform::DynamicUniformIndex

*Struct*

Stores the index of a uniform inside of [`ComponentUniforms`].

**Generic Parameters:**
- C

**Methods:**

- `fn index(self: &Self) -> u32`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_render::uniform::UniformComponentPlugin

*Struct*

This plugin prepares the components of the corresponding type for the GPU
by transforming them into uniforms.

They can then be accessed from the [`ComponentUniforms`] resource.
For referencing the newly created uniforms a [`DynamicUniformIndex`] is inserted
for every processed entity.

Therefore it sets up the [`RenderSystems::Prepare`] step
for the specified [`ExtractComponent`](`crate::extract_component::ExtractComponent`).

**Generic Parameters:**
- C

**Tuple Struct**: `()`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



