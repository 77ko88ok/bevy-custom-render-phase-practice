**bevy_post_process > effect_stack**

# Module: effect_stack

## Contents

**Structs**

- [`EffectStackPlugin`](#effectstackplugin) - A plugin that implements a built-in postprocessing stack with some common
- [`PostProcessingPipeline`](#postprocessingpipeline) - GPU pipeline data for the built-in postprocessing stack.
- [`PostProcessingPipelineId`](#postprocessingpipelineid) - A component attached to cameras in the render world that stores the
- [`PostProcessingPipelineKey`](#postprocessingpipelinekey) - A key that uniquely identifies a built-in postprocessing pipeline.
- [`PostProcessingUniformBufferOffsets`](#postprocessinguniformbufferoffsets) - A component, part of the render world, that stores the appropriate byte
- [`PostProcessingUniformBuffers`](#postprocessinguniformbuffers) - A resource, part of the render world, that stores the uniform buffers for

---

## bevy_post_process::effect_stack::EffectStackPlugin

*Struct*

A plugin that implements a built-in postprocessing stack with some common
effects.

Includes:

- Chromatic Aberration
- Lens Distortion
- Vignette

**Unit Struct**

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_post_process::effect_stack::PostProcessingPipeline

*Struct*

GPU pipeline data for the built-in postprocessing stack.

This is stored in the render world.

**Traits:** Resource

**Trait Implementations:**

- **SpecializedRenderPipeline**
  - `fn specialize(self: &Self, key: <Self as >::Key) -> RenderPipelineDescriptor`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_post_process::effect_stack::PostProcessingPipelineId

*Struct*

A component attached to cameras in the render world that stores the
specialized pipeline ID for the built-in postprocessing stack.

**Tuple Struct**: `()`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_post_process::effect_stack::PostProcessingPipelineKey

*Struct*

A key that uniquely identifies a built-in postprocessing pipeline.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_post_process::effect_stack::PostProcessingUniformBufferOffsets

*Struct*

A component, part of the render world, that stores the appropriate byte
offset within the [`PostProcessingUniformBuffers`] for the camera it's
attached to.

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_post_process::effect_stack::PostProcessingUniformBuffers

*Struct*

A resource, part of the render world, that stores the uniform buffers for
post-processing effects.

This currently holds buffers for [`ChromaticAberrationUniform`] and
[`VignetteUniform`], allowing them to be uploaded to the GPU efficiently.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



