**bevy_render > render_resource > pipeline_specializer**

# Module: render_resource::pipeline_specializer

## Contents

**Structs**

- [`SpecializedComputePipelines`](#specializedcomputepipelines) - A convenience cache for creating different variants of a compute pipeline based on some key.
- [`SpecializedMeshPipelines`](#specializedmeshpipelines) - A cache of different variants of a render pipeline based on a key and the particular mesh's
- [`SpecializedRenderPipelines`](#specializedrenderpipelines) - A convenience cache for creating different variants of a render pipeline based on some key.

**Traits**

- [`SpecializedComputePipeline`](#specializedcomputepipeline) - A trait that allows constructing different variants of a compute pipeline from a key.
- [`SpecializedMeshPipeline`](#specializedmeshpipeline) - A trait that allows constructing different variants of a render pipeline from a key and the
- [`SpecializedRenderPipeline`](#specializedrenderpipeline) - A trait that allows constructing different variants of a render pipeline from a key.

---

## bevy_render::render_resource::pipeline_specializer::SpecializedComputePipeline

*Trait*

A trait that allows constructing different variants of a compute pipeline from a key.

Note: This is intended for modifying your pipeline descriptor on the basis of a key. If your key
contains no data then you don't need to specialize. For example, if you are using the
[`AsBindGroup`](crate::render_resource::AsBindGroup) without the `#[bind_group_data]` attribute,
you don't need to specialize. Instead, create the pipeline directly from [`PipelineCache`] and
store its ID.

See [`SpecializedComputePipelines`] for more info.

**Methods:**

- `Key`: The key that defines each "variant" of the compute pipeline.
- `specialize`: Construct a new compute pipeline based on the provided key.



## bevy_render::render_resource::pipeline_specializer::SpecializedComputePipelines

*Struct*

A convenience cache for creating different variants of a compute pipeline based on some key.

Some compute pipelines may need to be configured differently depending on the exact situation.
This cache allows constructing different compute pipelines for each situation based on a key,
making it easy to A) construct the necessary pipelines, and B) reuse already constructed
pipelines.

Note: This is intended for modifying your pipeline descriptor on the basis of a key. If your key
contains no data then you don't need to specialize. For example, if you are using the
[`AsBindGroup`](crate::render_resource::AsBindGroup) without the `#[bind_group_data]` attribute,
you don't need to specialize. Instead, create the pipeline directly from [`PipelineCache`] and
store its ID.

**Generic Parameters:**
- S

**Methods:**

- `fn specialize(self: & mut Self, cache: &PipelineCache, specialize_pipeline: &S, key: <S as >::Key) -> CachedComputePipelineId` - Get or create a specialized instance of the pipeline corresponding to `key`.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_render::render_resource::pipeline_specializer::SpecializedMeshPipeline

*Trait*

A trait that allows constructing different variants of a render pipeline from a key and the
particular mesh's vertex buffer layout.

See [`SpecializedMeshPipelines`] for more info.

**Methods:**

- `Key`: The key that defines each "variant" of the render pipeline.
- `specialize`: Construct a new render pipeline based on the provided key and vertex layout.



## bevy_render::render_resource::pipeline_specializer::SpecializedMeshPipelines

*Struct*

A cache of different variants of a render pipeline based on a key and the particular mesh's
vertex buffer layout.

**Generic Parameters:**
- S

**Methods:**

- `fn get_pipeline(self: &Self, key: &<S as >::Key, layout: &MeshVertexBufferLayoutRef) -> Option<CachedRenderPipelineId>`
- `fn specialize(self: & mut Self, cache: &PipelineCache, pipeline_specializer: &S, key: <S as >::Key, layout: &MeshVertexBufferLayoutRef) -> Result<CachedRenderPipelineId, SpecializedMeshPipelineError>` - Construct a new render pipeline based on the provided key and the mesh's vertex buffer

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_render::render_resource::pipeline_specializer::SpecializedRenderPipeline

*Trait*

A trait that allows constructing different variants of a render pipeline from a key.

Note: This is intended for modifying your pipeline descriptor on the basis of a key. If your key
contains no data then you don't need to specialize. For example, if you are using the
[`AsBindGroup`](crate::render_resource::AsBindGroup) without the `#[bind_group_data]` attribute,
you don't need to specialize. Instead, create the pipeline directly from [`PipelineCache`] and
store its ID.

See [`SpecializedRenderPipelines`] for more info.

**Methods:**

- `Key`: The key that defines each "variant" of the render pipeline.
- `specialize`: Construct a new render pipeline based on the provided key.



## bevy_render::render_resource::pipeline_specializer::SpecializedRenderPipelines

*Struct*

A convenience cache for creating different variants of a render pipeline based on some key.

Some render pipelines may need to be configured differently depending on the exact situation.
This cache allows constructing different render pipelines for each situation based on a key,
making it easy to A) construct the necessary pipelines, and B) reuse already constructed
pipelines.

Note: This is intended for modifying your pipeline descriptor on the basis of a key. If your key
contains no data then you don't need to specialize. For example, if you are using the
[`AsBindGroup`](crate::render_resource::AsBindGroup) without the `#[bind_group_data]` attribute,
you don't need to specialize. Instead, create the pipeline directly from [`PipelineCache`] and
store its ID.

**Generic Parameters:**
- S

**Methods:**

- `fn specialize(self: & mut Self, cache: &PipelineCache, pipeline_specializer: &S, key: <S as >::Key) -> CachedRenderPipelineId` - Get or create a specialized instance of the pipeline corresponding to `key`.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



