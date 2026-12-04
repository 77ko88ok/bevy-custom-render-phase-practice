**bevy_render > render_resource > pipeline_cache > PipelineCache**

# Module: render_resource::pipeline_cache::PipelineCache

## Contents

**Functions**

- [`get_compute_pipeline`](#get_compute_pipeline) - Try to retrieve a compute pipeline GPU object from a cached ID.
- [`get_compute_pipeline_state`](#get_compute_pipeline_state) - Get the state of a cached compute pipeline.
- [`get_render_pipeline`](#get_render_pipeline) - Try to retrieve a render pipeline GPU object from a cached ID.
- [`get_render_pipeline_state`](#get_render_pipeline_state) - Get the state of a cached render pipeline.
- [`process_queue`](#process_queue) - Process the pipeline queue and create all pending pipelines if possible.
- [`queue_compute_pipeline`](#queue_compute_pipeline) - Insert a compute pipeline into the cache, and queue its creation.
- [`queue_mesh_pipeline`](#queue_mesh_pipeline) - Insert a mesh pipeline into the cache, and queue its creation.
- [`queue_render_pipeline`](#queue_render_pipeline) - Insert a render pipeline into the cache, and queue its creation.

---

## bevy_render::render_resource::pipeline_cache::PipelineCache::get_compute_pipeline

*Function*

Try to retrieve a compute pipeline GPU object from a cached ID.

# Returns

This method returns a successfully created compute pipeline if any, or `None` if the pipeline
was not created yet or if there was an error during creation. You can check the actual creation
state with [`PipelineCache::get_compute_pipeline_state()`].

```rust
fn get_compute_pipeline(self: &Self, id: CachedComputePipelineId) -> Option<&ComputePipeline>
```



## bevy_render::render_resource::pipeline_cache::PipelineCache::get_compute_pipeline_state

*Function*

Get the state of a cached compute pipeline.

See [`PipelineCache::queue_compute_pipeline()`].

```rust
fn get_compute_pipeline_state(self: &Self, id: CachedComputePipelineId) -> &CachedPipelineState
```



## bevy_render::render_resource::pipeline_cache::PipelineCache::get_render_pipeline

*Function*

Try to retrieve a render pipeline GPU object from a cached ID.

# Returns

This method returns a successfully created render pipeline if any, or `None` if the pipeline
was not created yet or if there was an error during creation. You can check the actual creation
state with [`PipelineCache::get_render_pipeline_state()`].

```rust
fn get_render_pipeline(self: &Self, id: CachedRenderPipelineId) -> Option<&RenderPipeline>
```



## bevy_render::render_resource::pipeline_cache::PipelineCache::get_render_pipeline_state

*Function*

Get the state of a cached render pipeline.

See [`PipelineCache::queue_render_pipeline()`].

```rust
fn get_render_pipeline_state(self: &Self, id: CachedRenderPipelineId) -> &CachedPipelineState
```



## bevy_render::render_resource::pipeline_cache::PipelineCache::process_queue

*Function*

Process the pipeline queue and create all pending pipelines if possible.

This is generally called automatically during the [`RenderSystems::Render`] step, but can
be called manually to force creation at a different time.

[`RenderSystems::Render`]: crate::RenderSystems::Render

```rust
fn process_queue(self: & mut Self)
```



## bevy_render::render_resource::pipeline_cache::PipelineCache::queue_compute_pipeline

*Function*

Insert a compute pipeline into the cache, and queue its creation.

The pipeline is always inserted and queued for creation. There is no attempt to deduplicate it with
an already cached pipeline.

# Returns

This method returns the unique compute shader ID of the cached pipeline, which can be used to query
the caching state with [`get_compute_pipeline_state()`] and to retrieve the created GPU pipeline once
it's ready with [`get_compute_pipeline()`].

[`get_compute_pipeline_state()`]: PipelineCache::get_compute_pipeline_state
[`get_compute_pipeline()`]: PipelineCache::get_compute_pipeline

```rust
fn queue_compute_pipeline(self: &Self, descriptor: ComputePipelineDescriptor) -> CachedComputePipelineId
```



## bevy_render::render_resource::pipeline_cache::PipelineCache::queue_mesh_pipeline

*Function*

Insert a mesh pipeline into the cache, and queue its creation.

The pipeline is always inserted and queued for creation. There is no attempt to deduplicate it with
an already cached pipeline.

# Returns

This method returns the unique mesh shader ID of the cached pipeline, which can be used to query
the caching state with [`get_render_pipeline_state()`] and to retrieve the created GPU pipeline once
it's ready with [`get_render_pipeline()`].

[`get_render_pipeline_state()`]: PipelineCache::get_render_pipeline_state
[`get_render_pipeline()`]: PipelineCache::get_render_pipeline

```rust
fn queue_mesh_pipeline(self: &Self, descriptor: MeshPipelineDescriptor) -> CachedRenderPipelineId
```



## bevy_render::render_resource::pipeline_cache::PipelineCache::queue_render_pipeline

*Function*

Insert a render pipeline into the cache, and queue its creation.

The pipeline is always inserted and queued for creation. There is no attempt to deduplicate it with
an already cached pipeline.

# Returns

This method returns the unique render shader ID of the cached pipeline, which can be used to query
the caching state with [`get_render_pipeline_state()`] and to retrieve the created GPU pipeline once
it's ready with [`get_render_pipeline()`].

[`get_render_pipeline_state()`]: PipelineCache::get_render_pipeline_state
[`get_render_pipeline()`]: PipelineCache::get_render_pipeline

```rust
fn queue_render_pipeline(self: &Self, descriptor: RenderPipelineDescriptor) -> CachedRenderPipelineId
```



