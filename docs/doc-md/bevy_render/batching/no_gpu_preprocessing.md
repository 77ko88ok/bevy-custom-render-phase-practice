**bevy_render > batching > no_gpu_preprocessing**

# Module: batching::no_gpu_preprocessing

## Contents

**Structs**

- [`BatchedInstanceBuffer`](#batchedinstancebuffer) - The GPU buffers holding the data needed to render batches.

**Functions**

- [`batch_and_prepare_binned_render_phase`](#batch_and_prepare_binned_render_phase) - Creates batches for a render phase that uses bins, when GPU batch data
- [`batch_and_prepare_sorted_render_phase`](#batch_and_prepare_sorted_render_phase) - Batch the items in a sorted render phase, when GPU instance buffer building
- [`clear_batched_cpu_instance_buffers`](#clear_batched_cpu_instance_buffers) - A system that clears out the [`BatchedInstanceBuffer`] for the frame.
- [`write_batched_instance_buffer`](#write_batched_instance_buffer) - Writes the instance buffer data to the GPU.

---

## bevy_render::batching::no_gpu_preprocessing::BatchedInstanceBuffer

*Struct*

The GPU buffers holding the data needed to render batches.

For example, in the 3D PBR pipeline this holds `MeshUniform`s, which are the
`BD` type parameter in that mode.

**Generic Parameters:**
- BD

**Tuple Struct**: `(crate::GpuArrayBuffer<BD>)`

**Methods:**

- `fn new(limits: &Limits) -> Self` - Creates a new buffer.
- `fn instance_data_binding(self: &Self) -> Option<BindingResource>` - Returns the binding of the buffer that contains the per-instance data.

**Traits:** Resource

**Trait Implementations:**

- **FromWorld**
  - `fn from_world(world: & mut World) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_render::batching::no_gpu_preprocessing::batch_and_prepare_binned_render_phase

*Function*

Creates batches for a render phase that uses bins, when GPU batch data
building isn't in use.

```rust
fn batch_and_prepare_binned_render_phase<BPI, GFBD>(gpu_array_buffer: bevy_ecs::system::ResMut<BatchedInstanceBuffer<<GFBD as >::BufferData>>, phases: bevy_ecs::system::ResMut<crate::ViewBinnedRenderPhases<BPI>>, param: bevy_ecs::system::StaticSystemParam<<GFBD as >::Param>)
```



## bevy_render::batching::no_gpu_preprocessing::batch_and_prepare_sorted_render_phase

*Function*

Batch the items in a sorted render phase, when GPU instance buffer building
isn't in use. This means comparing metadata needed to draw each phase item
and trying to combine the draws into a batch.

```rust
fn batch_and_prepare_sorted_render_phase<I, GBD>(batched_instance_buffer: bevy_ecs::system::ResMut<BatchedInstanceBuffer<<GBD as >::BufferData>>, phases: bevy_ecs::system::ResMut<crate::ViewSortedRenderPhases<I>>, param: bevy_ecs::system::StaticSystemParam<<GBD as >::Param>)
```



## bevy_render::batching::no_gpu_preprocessing::clear_batched_cpu_instance_buffers

*Function*

A system that clears out the [`BatchedInstanceBuffer`] for the frame.

This needs to run before the CPU batched instance buffers are used.

```rust
fn clear_batched_cpu_instance_buffers<GBD>(cpu_batched_instance_buffer: Option<bevy_ecs::system::ResMut<BatchedInstanceBuffer<<GBD as >::BufferData>>>)
```



## bevy_render::batching::no_gpu_preprocessing::write_batched_instance_buffer

*Function*

Writes the instance buffer data to the GPU.

```rust
fn write_batched_instance_buffer<GBD>(render_device: bevy_ecs::system::Res<crate::RenderDevice>, render_queue: bevy_ecs::system::Res<crate::RenderQueue>, cpu_batched_instance_buffer: bevy_ecs::system::ResMut<BatchedInstanceBuffer<<GBD as >::BufferData>>)
```



