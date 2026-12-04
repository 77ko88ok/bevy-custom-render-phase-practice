**bevy_render > batching**

# Module: batching

## Contents

**Modules**

- [`gpu_preprocessing`](#gpu_preprocessing) - Batching functionality when GPU preprocessing is in use.
- [`no_gpu_preprocessing`](#no_gpu_preprocessing) - Batching functionality when GPU preprocessing isn't in use.

**Structs**

- [`NoAutomaticBatching`](#noautomaticbatching) - Add this component to mesh entities to disable automatic batching

**Functions**

- [`sort_binned_render_phase`](#sort_binned_render_phase) - Sorts a render phase that uses bins.

**Traits**

- [`GetBatchData`](#getbatchdata) - A trait to support getting data used for batching draw commands via phase
- [`GetFullBatchData`](#getfullbatchdata) - A trait to support getting data used for batching draw commands via phase

---

## bevy_render::batching::GetBatchData

*Trait*

A trait to support getting data used for batching draw commands via phase
items.

This is a simple version that only allows for sorting, not binning, as well
as only CPU processing, not GPU preprocessing. For these fancier features,
see [`GetFullBatchData`].

**Methods:**

- `Param`: The system parameters [`GetBatchData::get_batch_data`] needs in
- `BatchCompareData`: Data used for comparison between phase items to decide whether items can
- `BatchSetCompareData`: Data used for comparison between phase items to decide whether items can
- `BufferData`: The per-instance data to be inserted into the
- `get_batch_data`: Get the per-instance data to be inserted into the



## bevy_render::batching::GetFullBatchData

*Trait*

A trait to support getting data used for batching draw commands via phase
items.

This version allows for binning and GPU preprocessing.

**Methods:**

- `BufferInputData`: The per-instance data that was inserted into the
- `get_binned_batch_data`: Get the per-instance data to be inserted into the
- `get_index_and_compare_data`: Returns the index of the [`GetFullBatchData::BufferInputData`] that the
- `get_binned_index`: Returns the index of the [`GetFullBatchData::BufferInputData`] that the
- `write_batch_indirect_parameters_metadata`: Writes the [`gpu_preprocessing::IndirectParametersMetadata`] necessary



## bevy_render::batching::NoAutomaticBatching

*Struct*

Add this component to mesh entities to disable automatic batching

**Unit Struct**

**Traits:** Copy

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## Module: gpu_preprocessing

Batching functionality when GPU preprocessing is in use.



## Module: no_gpu_preprocessing

Batching functionality when GPU preprocessing isn't in use.



## bevy_render::batching::sort_binned_render_phase

*Function*

Sorts a render phase that uses bins.

```rust
fn sort_binned_render_phase<BPI>(phases: bevy_ecs::ResMut<crate::ViewBinnedRenderPhases<BPI>>)
```



