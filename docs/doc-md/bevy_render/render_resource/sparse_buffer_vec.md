**bevy_render > render_resource > sparse_buffer_vec**

# Module: render_resource::sparse_buffer_vec

## Contents

**Structs**

- [`AtomicSparseBufferVec`](#atomicsparsebuffervec) - A GPU buffer that can grow, can be updated atomically from multiple threads
- [`SparseBufferId`](#sparsebufferid) - A globally-unique ID that identifies this sparse buffer.
- [`SparseBufferPlugin`](#sparsebufferplugin) - A plugin that allows sparse updates of GPU buffers if only a small number of
- [`SparseBufferUpdateBindGroup`](#sparsebufferupdatebindgroup) - A single bind group for the sparse buffer update shader.
- [`SparseBufferUpdateBindGroups`](#sparsebufferupdatebindgroups) - A resource, part of the render world, that stores the bind groups for each
- [`SparseBufferUpdateJob`](#sparsebufferupdatejob) - Describes a sparse update operation for a buffer.
- [`SparseBufferUpdateJobs`](#sparsebufferupdatejobs) - A resource, part of the render world, that stores all pending sparse updates
- [`SparseBufferUpdatePipelines`](#sparsebufferupdatepipelines) - Pipelines for the sparse buffer update shader.

**Functions**

- [`init_sparse_buffer_update_bind_groups`](#init_sparse_buffer_update_bind_groups)
- [`init_sparse_buffer_update_pipelines`](#init_sparse_buffer_update_pipelines)
- [`update_sparse_buffers`](#update_sparse_buffers) - A system, part of the render graph, that performs sparse buffer updates to

**Type Aliases**

- [`SparseBufferHandle`](#sparsebufferhandle) - An object that allows the sparse buffer ID to be query and holds the bind

---

## bevy_render::render_resource::sparse_buffer_vec::AtomicSparseBufferVec

*Struct*

A GPU buffer that can grow, can be updated atomically from multiple threads
on the CPU, and is sparsely updated on the GPU if only a small number of
elements have changed.

This type is similar to
[`crate::render_resource::buffer_vec::AtomicRawBufferVec`], but instead of
reuploading the entire buffer to the GPU when it's changed, it tracks
changes on a per-element level and uploads only the elements that changed if
the number of such elements is small. It uses a compute shader to scatter
those changed elements.

As the stored data is [`AtomicPod`], multiple threads may update the buffer
simultaneously. Note that, like
[`crate::render_resource::buffer_vec::AtomicRawBufferVec`], only existing
elements may be updated from multiple threads; new data still requires
exclusive access.

`T` must have a size that's a multiple of 4.

**Generic Parameters:**
- T

**Methods:**

- `fn new(buffer_usages: BufferUsages, label: Arc<str>) -> Self` - Creates a new [`AtomicSparseBufferVec`] with the given set of buffer
- `fn len(self: &Self) -> u32` - Returns the number of elements in the CPU side copy of the buffer.
- `fn is_empty(self: &Self) -> bool` - Returns true if there are no elements in the CPU side copy of the buffer.
- `fn buffer(self: &Self) -> Option<&Buffer>` - Returns a handle to the buffer, if the data has been uploaded.
- `fn clear(self: & mut Self)` - Removes all elements from the buffer.
- `fn get(self: &Self, index: u32) -> T` - Copies a value out of the buffer.
- `fn set(self: &Self, index: u32, value: T)` - Sets the value at the given index.
- `fn push(self: & mut Self, value: T) -> u32` - Adds a new value and returns its index.
- `fn reserve(self: & mut Self, new_capacity: usize, render_device: &RenderDevice)` - Ensures that the backing buffer for this buffer vector is present and
- `fn grow(self: & mut Self, new_len: u32)` - Grows the buffer by adding default values so that it's at least the
- `fn write_buffers(self: & mut Self, render_device: &RenderDevice, render_queue: &RenderQueue)` - Writes the data to the GPU, either via a sparse upload or a bulk data
- `fn prepare_to_populate_buffers(self: & mut Self, render_device: &RenderDevice, pipeline_cache: &PipelineCache, sparse_buffer_update_jobs: & mut SparseBufferUpdateJobs, sparse_buffer_update_bind_groups: & mut SparseBufferUpdateBindGroups, sparse_buffer_update_pipelines: &SparseBufferUpdatePipelines)` - If a sparse update has been scheduled, prepares all GPU resources
- `fn grow_and_set(self: & mut Self, index: u32, value: T)` - Sets the value at the given index, growing the buffer if the index isn't in range.
- `fn set_if_changed(self: &Self, index: u32, value: T)` - Sets the value at an index that's already in range, without growing the buffer.



## bevy_render::render_resource::sparse_buffer_vec::SparseBufferHandle

*Type Alias*: `alloc::sync::Arc<SparseBufferId>`

An object that allows the sparse buffer ID to be query and holds the bind
group for that sparse buffer alive.

Each sparse buffer holds a strong reference to this handle, and the
[`SparseBufferUpdateBindGroups`] resource contains a weak map from this
handle to the bind group. This setup ensures that, when the sparse buffer is
freed, the bind groups for that sparse buffer are freed as well.



## bevy_render::render_resource::sparse_buffer_vec::SparseBufferId

*Struct*

A globally-unique ID that identifies this sparse buffer.

**Tuple Struct**: `(u64)`

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## bevy_render::render_resource::sparse_buffer_vec::SparseBufferPlugin

*Struct*

A plugin that allows sparse updates of GPU buffers if only a small number of
elements have changed.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
  - `fn finish(self: &Self, app: & mut App)`



## bevy_render::render_resource::sparse_buffer_vec::SparseBufferUpdateBindGroup

*Struct*

A single bind group for the sparse buffer update shader.



## bevy_render::render_resource::sparse_buffer_vec::SparseBufferUpdateBindGroups

*Struct*

A resource, part of the render world, that stores the bind groups for each
sparse buffer.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_render::render_resource::sparse_buffer_vec::SparseBufferUpdateJob

*Struct*

Describes a sparse update operation for a buffer.



## bevy_render::render_resource::sparse_buffer_vec::SparseBufferUpdateJobs

*Struct*

A resource, part of the render world, that stores all pending sparse updates
to buffers.

**Tuple Struct**: `(Vec<SparseBufferUpdateJob>)`

**Traits:** Resource

**Trait Implementations:**

- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_render::render_resource::sparse_buffer_vec::SparseBufferUpdatePipelines

*Struct*

Pipelines for the sparse buffer update shader.

This shader is shared among all sparse buffer vectors.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **SpecializedComputePipeline**
  - `fn specialize(self: &Self, key: <Self as >::Key) -> ComputePipelineDescriptor`



## bevy_render::render_resource::sparse_buffer_vec::init_sparse_buffer_update_bind_groups

*Function*

```rust
fn init_sparse_buffer_update_bind_groups(commands: bevy_ecs::Commands, specialized_sparse_buffer_update_pipelines: bevy_ecs::ResMut<crate::SpecializedComputePipelines<SparseBufferUpdatePipelines>>, pipeline_cache: bevy_ecs::Res<crate::PipelineCache>, sparse_buffer_update_pipelines: bevy_ecs::Res<SparseBufferUpdatePipelines>)
```



## bevy_render::render_resource::sparse_buffer_vec::init_sparse_buffer_update_pipelines

*Function*

```rust
fn init_sparse_buffer_update_pipelines(commands: bevy_ecs::Commands, asset_server: bevy_ecs::Res<bevy_asset::AssetServer>, render_device: bevy_ecs::Res<crate::RenderDevice>)
```



## bevy_render::render_resource::sparse_buffer_vec::update_sparse_buffers

*Function*

A system, part of the render graph, that performs sparse buffer updates to
buffers for which only a small number of elements have changed.

This runs as early in the pipeline as possible so that sparse buffers can be
used for any subsequent pass.

Runs in [`RenderGraphSystems::Begin`].

```rust
fn update_sparse_buffers(sparse_buffer_update_jobs: bevy_ecs::Res<SparseBufferUpdateJobs>, sparse_buffer_update_bind_groups: bevy_ecs::Res<SparseBufferUpdateBindGroups>, pipeline_cache: bevy_ecs::Res<crate::PipelineCache>, render_context: crate::RenderContext)
```



