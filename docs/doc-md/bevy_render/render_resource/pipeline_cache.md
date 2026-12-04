**bevy_render > render_resource > pipeline_cache**

# Module: render_resource::pipeline_cache

## Contents

**Structs**

- [`CachedPipeline`](#cachedpipeline)
- [`PipelineCache`](#pipelinecache) - Cache for render and compute pipelines.

**Enums**

- [`CachedPipelineState`](#cachedpipelinestate) - State of a cached pipeline inserted into a [`PipelineCache`].
- [`Pipeline`](#pipeline) - A pipeline defining the data layout and shader logic for a specific GPU task.

---

## bevy_render::render_resource::pipeline_cache::CachedPipeline

*Struct*

**Fields:**
- `descriptor: bevy_material::descriptor::PipelineDescriptor`
- `state: CachedPipelineState`



## bevy_render::render_resource::pipeline_cache::CachedPipelineState

*Enum*

State of a cached pipeline inserted into a [`PipelineCache`].

**Variants:**
- `Queued` - The pipeline GPU object is queued for creation.
- `Creating(bevy_tasks::Task<Result<Pipeline, bevy_shader::ShaderCacheError>>)` - The pipeline GPU object is being created.
- `Ok(Pipeline)` - The pipeline GPU object was created successfully and is available (allocated on the GPU).
- `Err(bevy_shader::ShaderCacheError)` - An error occurred while trying to create the pipeline GPU object.

**Methods:**

- `fn unwrap(self: &Self) -> &Pipeline` - Convenience method to "unwrap" a pipeline state into its underlying GPU object.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_render::render_resource::pipeline_cache::Pipeline

*Enum*

A pipeline defining the data layout and shader logic for a specific GPU task.

Used to store a heterogenous collection of render and compute pipelines together.

**Variants:**
- `RenderPipeline(RenderPipeline)`
- `ComputePipeline(ComputePipeline)`
- `MeshPipeline(RenderPipeline)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_render::render_resource::pipeline_cache::PipelineCache

*Struct*

Cache for render and compute pipelines.

The cache stores existing render and compute pipelines allocated on the GPU, as well as
pending creation. Pipelines inserted into the cache are identified by a unique ID, which
can be used to retrieve the actual GPU object once it's ready. The creation of the GPU
pipeline object is deferred to the [`RenderSystems::Render`] step, just before the render
graph starts being processed, as this requires access to the GPU.

Note that the cache does not perform automatic deduplication of identical pipelines. It is
up to the user not to insert the same pipeline twice to avoid wasting GPU resources.

[`RenderSystems::Render`]: crate::RenderSystems::Render

**Methods:**

- `fn pipelines(self: &Self) -> impl Trait` - Returns an iterator over the pipelines in the pipeline cache.
- `fn waiting_pipelines(self: &Self) -> impl Trait` - Returns a iterator of the IDs of all currently waiting pipelines.
- `fn new(device: RenderDevice, synchronous_pipeline_compilation: bool) -> Self` - Create a new pipeline cache associated with the given render device.
- `fn get_render_pipeline_state(self: &Self, id: CachedRenderPipelineId) -> &CachedPipelineState` - Get the state of a cached render pipeline.
- `fn get_compute_pipeline_state(self: &Self, id: CachedComputePipelineId) -> &CachedPipelineState` - Get the state of a cached compute pipeline.
- `fn get_render_pipeline_descriptor(self: &Self, id: CachedRenderPipelineId) -> &RenderPipelineDescriptor` - Get the render pipeline descriptor a cached render pipeline was inserted from.
- `fn get_compute_pipeline_descriptor(self: &Self, id: CachedComputePipelineId) -> &ComputePipelineDescriptor` - Get the compute pipeline descriptor a cached render pipeline was inserted from.
- `fn get_mesh_pipeline_descriptor(self: &Self, id: CachedRenderPipelineId) -> &MeshPipelineDescriptor` - Get the mesh pipeline descriptor a cached mesh pipeline was inserted from.
- `fn get_render_pipeline(self: &Self, id: CachedRenderPipelineId) -> Option<&RenderPipeline>` - Try to retrieve a render pipeline GPU object from a cached ID.
- `fn block_on_render_pipeline(self: & mut Self, id: CachedRenderPipelineId)` - Wait for a render pipeline to finish compiling.
- `fn get_compute_pipeline(self: &Self, id: CachedComputePipelineId) -> Option<&ComputePipeline>` - Try to retrieve a compute pipeline GPU object from a cached ID.
- `fn queue_render_pipeline(self: &Self, descriptor: RenderPipelineDescriptor) -> CachedRenderPipelineId` - Insert a render pipeline into the cache, and queue its creation.
- `fn queue_compute_pipeline(self: &Self, descriptor: ComputePipelineDescriptor) -> CachedComputePipelineId` - Insert a compute pipeline into the cache, and queue its creation.
- `fn queue_mesh_pipeline(self: &Self, descriptor: MeshPipelineDescriptor) -> CachedRenderPipelineId` - Insert a mesh pipeline into the cache, and queue its creation.
- `fn get_bind_group_layout(self: &Self, bind_group_layout_descriptor: &BindGroupLayoutDescriptor) -> BindGroupLayout`
- `fn set_shader(self: & mut Self, id: AssetId<Shader>, shader: Shader)` - Inserts a [`Shader`] into this cache with the provided [`AssetId`].
- `fn remove_shader(self: & mut Self, shader: AssetId<Shader>)` - Removes a [`Shader`] from this cache if it exists.
- `fn process_queue(self: & mut Self)` - Process the pipeline queue and create all pending pipelines if possible.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



