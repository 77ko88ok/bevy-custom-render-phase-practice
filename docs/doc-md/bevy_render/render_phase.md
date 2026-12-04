**bevy_render > render_phase**

# Module: render_phase

## Contents

**Structs**

- [`BinnedRenderPhase`](#binnedrenderphase) - A collection of all rendering instructions, that will be executed by the GPU, for a
- [`BinnedRenderPhaseBatch`](#binnedrenderphasebatch) - Information about a single batch of entities rendered using binned phase
- [`BinnedRenderPhaseBatchSet`](#binnedrenderphasebatchset) - A group of entities that will be batched together into a single multi-draw
- [`BinnedRenderPhasePlugin`](#binnedrenderphaseplugin) - A convenient abstraction for adding all the systems necessary for a binned
- [`CachedBinKey`](#cachedbinkey) - Information that we use to identify a cached entity in a bin.
- [`CachedBinnedEntity`](#cachedbinnedentity) - Information that we keep about an entity currently within a bin.
- [`GpuRenderBinnedMeshInstance`](#gpurenderbinnedmeshinstance) - A single mesh instance in a bin.
- [`InputUniformIndex`](#inputuniformindex) - The index of the uniform describing this object in the GPU buffer, when GPU
- [`NonMeshEntities`](#nonmeshentities) - Information about [`BinnedRenderPhaseType::NonMesh`] entities.
- [`RenderBin`](#renderbin) - All entities that share a mesh and a material and can be batched as part of
- [`RenderMultidrawableBatchSet`](#rendermultidrawablebatchset) - A collection of mesh instances that can be drawn together, sorted into bins.
- [`RenderMultidrawableBatchSetGpuBuffers`](#rendermultidrawablebatchsetgpubuffers) - The GPU buffers that go along with [`RenderMultidrawableBatchSet`].
- [`RenderMultidrawableBin`](#rendermultidrawablebin) - Information about each bin that the [`RenderMultidrawableBatchSet`]
- [`SetItemPipeline`](#setitempipeline) - A [`RenderCommand`] that sets the pipeline for the [`CachedRenderPipelinePhaseItem`].
- [`SortedRenderPhase`](#sortedrenderphase) - A collection of all items to be rendered that will be encoded to GPU
- [`SortedRenderPhasePlugin`](#sortedrenderphaseplugin) - A convenient abstraction for adding all the systems necessary for a sorted
- [`UnbatchableBinnedEntities`](#unbatchablebinnedentities) - Information about the unbatchable entities in a bin.
- [`ViewBinnedRenderPhases`](#viewbinnedrenderphases) - Stores the rendering instructions for a single phase that uses bins in all
- [`ViewSortedRenderPhases`](#viewsortedrenderphases) - Stores the rendering instructions for a single phase that sorts items in all

**Enums**

- [`BinnedRenderPhaseBatchSets`](#binnedrenderphasebatchsets) - How we store and render the batch sets.
- [`BinnedRenderPhaseType`](#binnedrenderphasetype) - Identifies the list within [`BinnedRenderPhase`] that a phase item is to be
- [`PhaseItemExtraIndex`](#phaseitemextraindex) - The "extra index" associated with some [`PhaseItem`]s, alongside the

**Functions**

- [`sort_phase_system`](#sort_phase_system) - This system sorts the [`PhaseItem`]s of all [`SortedRenderPhase`]s of this

**Traits**

- [`BinnedPhaseItem`](#binnedphaseitem) - Represents phase items that are placed into bins. The `BinKey` specifies
- [`CachedRenderPipelinePhaseItem`](#cachedrenderpipelinephaseitem) - A [`PhaseItem`] item, that automatically sets the appropriate render pipeline,
- [`PhaseItem`](#phaseitem) - An item (entity of the render world) which will be drawn to a texture or the screen,
- [`PhaseItemBatchSetKey`](#phaseitembatchsetkey) - A key used to combine batches into batch sets.
- [`SortedPhaseItem`](#sortedphaseitem) - Represents phase items that must be sorted. The `SortKey` specifies the

**Constants**

- [`UNIFORM_ALLOCATION_WORKGROUP_SIZE`](#uniform_allocation_workgroup_size) - The number of threads per workgroup in the `allocate_uniforms` shader.

---

## bevy_render::render_phase::BinnedPhaseItem

*Trait*

Represents phase items that are placed into bins. The `BinKey` specifies
which bin they're to be placed in. Bin keys are sorted, and items within the
same bin are eligible to be batched together. The elements within the bins
aren't themselves sorted.

An example of a binned phase item is `Opaque3d`, for which the rendering
order isn't critical.

**Methods:**

- `BinKey`: The key used for binning [`PhaseItem`]s into bins. Order the members of
- `BatchSetKey`: The key used to combine batches into batch sets.
- `new`: Creates a new binned phase item from the key and per-entity data.



## bevy_render::render_phase::BinnedRenderPhase

*Struct*

A collection of all rendering instructions, that will be executed by the GPU, for a
single render phase for a single view.

Each view (camera, or shadow-casting light, etc.) can have one or multiple render phases.
They are used to queue entities for rendering.
Multiple phases might be required due to different sorting/batching behaviors
(e.g. opaque: front to back, transparent: back to front) or because one phase depends on
the rendered texture of the previous phase (e.g. for screen-space reflections).
All [`PhaseItem`]s are then rendered using a single [`TrackedRenderPass`].
The render pass might be reused for multiple phases to reduce GPU overhead.

This flavor of render phase is used for phases in which the ordering is less
critical: for example, `Opaque3d`. It's generally faster than the
alternative [`SortedRenderPhase`].

**Generic Parameters:**
- BPI

**Fields:**
- `multidrawable_meshes: indexmap::IndexMap<<BPI as >::BatchSetKey, RenderMultidrawableBatchSet<BPI>>` - The multidrawable bins.
- `batchable_meshes: indexmap::IndexMap<(<BPI as >::BatchSetKey, <BPI as >::BinKey), RenderBin>` - The bins corresponding to batchable items that aren't multidrawable.
- `unbatchable_meshes: indexmap::IndexMap<(<BPI as >::BatchSetKey, <BPI as >::BinKey), UnbatchableBinnedEntities>` - The unbatchable bins.
- `non_mesh_items: indexmap::IndexMap<(<BPI as >::BatchSetKey, <BPI as >::BinKey), NonMeshEntities>` - Items in the bin that aren't meshes at all.

**Methods:**

- `fn add(self: & mut Self, batch_set_key: <BPI as >::BatchSetKey, bin_key: <BPI as >::BinKey, (entity, main_entity): (Entity, MainEntity), input_uniform_index: InputUniformIndex, phase_type: BinnedRenderPhaseType)` - Bins a new entity.
- `fn update_cache(self: & mut Self, main_entity: MainEntity, cached_bin_key: Option<CachedBinKey<BPI>>)` - Inserts an entity into the cache with the given change tick.
- `fn render<'w>(self: &Self, render_pass: & mut TrackedRenderPass<'w>, world: &'w World, view: Entity) -> Result<(), DrawError>` - Encodes the GPU commands needed to render all entities in this phase.
- `fn is_empty(self: &Self) -> bool`
- `fn prepare_for_new_frame(self: & mut Self)`
- `fn remove(self: & mut Self, main_entity: MainEntity)` - Removes a single entity from its bin.



## bevy_render::render_phase::BinnedRenderPhaseBatch

*Struct*

Information about a single batch of entities rendered using binned phase
items.

**Fields:**
- `representative_entity: (Entity, crate::sync_world::MainEntity)` - An entity that's *representative* of this batch.
- `instance_range: core::Range<u32>` - The range of instance indices in this batch.
- `extra_index: PhaseItemExtraIndex` - The dynamic offset of the batch.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_render::render_phase::BinnedRenderPhaseBatchSet

*Struct*

A group of entities that will be batched together into a single multi-draw
call.

**Generic Parameters:**
- BK



## bevy_render::render_phase::BinnedRenderPhaseBatchSets

*Enum*

How we store and render the batch sets.

Each one of these corresponds to a [`GpuPreprocessingMode`].

**Generic Parameters:**
- BK

**Variants:**
- `DynamicUniforms(Vec<smallvec::SmallVec<[BinnedRenderPhaseBatch; 1]>>)` - Batches are grouped into batch sets based on dynamic uniforms.
- `Direct(Vec<BinnedRenderPhaseBatch>)` - Batches are never grouped into batch sets.
- `MultidrawIndirect(Vec<BinnedRenderPhaseBatchSet<BK>>)` - Batches are grouped together into batch sets based on their ability to



## bevy_render::render_phase::BinnedRenderPhasePlugin

*Struct*

A convenient abstraction for adding all the systems necessary for a binned
render phase to the render app.

This is the version used when the pipeline supports GPU preprocessing: e.g.
3D PBR meshes.

**Generic Parameters:**
- BPI
- GFBD

**Fields:**
- `debug_flags: crate::RenderDebugFlags` - Debugging flags that can optionally be set when constructing the renderer.

**Methods:**

- `fn new(debug_flags: RenderDebugFlags) -> Self`

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_render::render_phase::BinnedRenderPhaseType

*Enum*

Identifies the list within [`BinnedRenderPhase`] that a phase item is to be
placed in.

**Variants:**
- `MultidrawableMesh` - The item is a mesh that's eligible for multi-draw indirect rendering and
- `BatchableMesh` - The item is a mesh that can be batched with other meshes of the same type and
- `UnbatchableMesh` - The item is a mesh that's eligible for indirect rendering, but can't be
- `NonMesh` - The item isn't a mesh at all.

**Methods:**

- `fn mesh(batchable: bool, gpu_preprocessing_support: &GpuPreprocessingSupport) -> BinnedRenderPhaseType`

**Traits:** Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_render::render_phase::CachedBinKey

*Struct*

Information that we use to identify a cached entity in a bin.

**Generic Parameters:**
- BPI

**Fields:**
- `batch_set_key: <BPI as >::BatchSetKey` - The key of the batch set containing the entity.
- `bin_key: <BPI as >::BinKey` - The key of the bin containing the entity.
- `phase_type: BinnedRenderPhaseType` - The type of render phase that we use to render the entity: multidraw,

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_render::render_phase::CachedBinnedEntity

*Struct*

Information that we keep about an entity currently within a bin.

**Generic Parameters:**
- BPI

**Fields:**
- `cached_bin_key: Option<CachedBinKey<BPI>>` - Information that we use to identify a cached entity in a bin.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_render::render_phase::CachedRenderPipelinePhaseItem

*Trait*

A [`PhaseItem`] item, that automatically sets the appropriate render pipeline,
cached in the [`PipelineCache`].

You can use the [`SetItemPipeline`] render command to set the pipeline for this item.

**Methods:**

- `cached_pipeline`: The id of the render pipeline, cached in the [`PipelineCache`], that will be used to draw



## bevy_render::render_phase::GpuRenderBinnedMeshInstance

*Struct*

A single mesh instance in a bin.

This is a data structure shared between CPU and GPU. It is *not* sorted in
the [`RenderMultidrawableBatchSetGpuBuffers`]: mesh instances in any given
bin are not guaranteed to be adjacent.

**Traits:** Zeroable, ShaderSize, Copy, Pod

**Trait Implementations:**

- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut ::encase::private::Reader<B>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut ::encase::private::Writer<B>)`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut ::encase::private::Reader<B>)`



## bevy_render::render_phase::InputUniformIndex

*Struct*

The index of the uniform describing this object in the GPU buffer, when GPU
preprocessing is enabled.

For example, for 3D meshes, this is the index of the `MeshInputUniform` in
the buffer.

This field is ignored if GPU preprocessing isn't in use, such as (currently)
in the case of 2D meshes. In that case, it can be safely set to
[`core::default::Default::default`].

**Tuple Struct**: `(u32)`

**Traits:** Eq, Pod, Copy, Zeroable

**Trait Implementations:**

- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_render::render_phase::NonMeshEntities

*Struct*

Information about [`BinnedRenderPhaseType::NonMesh`] entities.

**Fields:**
- `entities: crate::sync_world::MainEntityHashMap<Entity>` - The entities.



## bevy_render::render_phase::PhaseItem

*Trait*

An item (entity of the render world) which will be drawn to a texture or the screen,
as part of a render phase.

The data required for rendering an entity is extracted from the main world in the
[`ExtractSchedule`](crate::ExtractSchedule).
Then it has to be queued up for rendering during the [`RenderSystems::Queue`],
by adding a corresponding phase item to a render phase.
Afterwards it will be possibly sorted and rendered automatically in the
[`RenderSystems::PhaseSort`] and [`RenderSystems::Render`], respectively.

`PhaseItem`s come in two flavors: [`BinnedPhaseItem`]s and
[`SortedPhaseItem`]s.

* Binned phase items have a `BinKey` which specifies what bin they're to be
  placed in. All items in the same bin are eligible to be batched together.
  The `BinKey`s are sorted, but the individual bin items aren't. Binned phase
  items are good for opaque meshes, in which the order of rendering isn't
  important. Generally, binned phase items are faster than sorted phase items.

* Sorted phase items, on the other hand, are placed into one large buffer
  and then sorted all at once. This is needed for transparent meshes, which
  have to be sorted back-to-front to render with the painter's algorithm.
  These types of phase items are generally slower than binned phase items.

**Methods:**

- `AUTOMATIC_BATCHING`: Whether or not this `PhaseItem` should be subjected to automatic batching. (Default: `true`)
- `entity`: The corresponding entity that will be drawn.
- `main_entity`: The main world entity represented by this `PhaseItem`.
- `draw_function`: Specifies the [`Draw`] function used to render the item.
- `batch_range`: The range of instances that the batch covers. After doing a batched draw, batch range
- `batch_range_mut`
- `extra_index`: Returns the [`PhaseItemExtraIndex`].
- `batch_range_and_extra_index_mut`: Returns a pair of mutable references to both the batch range and extra



## bevy_render::render_phase::PhaseItemBatchSetKey

*Trait*

A key used to combine batches into batch sets.

A *batch set* is a set of meshes that can potentially be multi-drawn
together.

**Methods:**

- `indexed`: Returns true if this batch set key describes indexed meshes or false if



## bevy_render::render_phase::PhaseItemExtraIndex

*Enum*

The "extra index" associated with some [`PhaseItem`]s, alongside the
indirect instance index.

Sometimes phase items require another index in addition to the range of
instances they already have. These can be:

* The *dynamic offset*: a `wgpu` dynamic offset into the uniform buffer of
  instance data. This is used on platforms that don't support storage
  buffers, to work around uniform buffer size limitations.

* The *indirect parameters index*: an index into the buffer that specifies
  the indirect parameters for this [`PhaseItem`]'s drawcall. This is used when
  indirect mode is on (as used for GPU culling).

Note that our indirect draw functionality requires storage buffers, so it's
impossible to have both a dynamic offset and an indirect parameters index.
This convenient fact allows us to pack both indices into a single `u32`.

**Variants:**
- `None` - No extra index is present.
- `DynamicOffset(u32)` - A `wgpu` dynamic offset into the uniform buffer of instance data. This
- `IndirectParametersIndex{ range: core::Range<u32>, batch_set_index: Option<nonmax::NonMaxU32> }` - An index into the buffer that specifies the indirect parameters for this

**Methods:**

- `fn maybe_indirect_parameters_index(indirect_parameters_index: Option<NonMaxU32>) -> PhaseItemExtraIndex` - Returns either an indirect parameters index or
- `fn maybe_dynamic_offset(dynamic_offset: Option<NonMaxU32>) -> PhaseItemExtraIndex` - Returns either a dynamic offset index or [`PhaseItemExtraIndex::None`],

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_render::render_phase::RenderBin

*Struct*

All entities that share a mesh and a material and can be batched as part of
a [`BinnedRenderPhase`].

**Methods:**

- `fn entities(self: &Self) -> &IndexMap<MainEntity, InputUniformIndex, EntityHash>` - Returns the [`IndexMap`] containing all the entities in the bin, along

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_render::render_phase::RenderMultidrawableBatchSet

*Struct*

A collection of mesh instances that can be drawn together, sorted into bins.

This data structure stores a list of entity indices corresponding to mesh
instances, along with the bins they live in. Each bin contains the offset of
the indirect parameters needed to draw that bin.

This data structure consists of both CPU and GPU parts. A schematic diagram
of the data structure is as follows:

```text
          Bin Key to
          Bin Index

         │    ...    │
         ├───────────┤
         │ Bin Key A │                                        Bins
         ├───────────┤                                      ┌────────────┐
         │ Bin Key B ├───┬─────────────────────────────────►│ Bin 1      │◄──────────────────┐
         ├───────────┤   │                                  └─┬──────────┤                   │
         │ Bin Key C │   │                                    │ Entity 3 │                   │
         ├───────────┤   │        Mesh Instance               ├──────────┤                   │
         │    ...    │   │        to Entity          ┌───────►│ Entity 7 ├────────┐          │
                         │                           │        ├──────────┤        │          │
                         │       │   ...    │        │        │ Entity 9 │        │          │
                         │       ├──────────┤        │      ┌─┴──────────┤        │          │
                         │       │ Entity 4 │        │      │ Bin 2      │        │          │
                         │       ├──────────┤        │      └─┬──────────┤        │          │
                         │       │ Entity 7 │◄───────┘        │   ...    │        │          │
                         │       ├──────────┤                                     │          │
                         │       │ Entity 1 │                                     │          │
                         │       ├──────────┤                                     │          │
                         │       │ Entity 3 │                                     │          │
                         │       ├──────────┤                                     │          │
                         │       │   ...    │                                     │          │
  CPU ▲                  │                                                        │          │
┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄│┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄│┄┄┄┄┄┄┄┄┄┄│┄
  GPU ▼                  │                                                        │          │
                         │                                     Binned Mesh        │          │
                         │                                     Instances          │          │
                         │                                                        │          │
                         │                                  │      ...        │   │          │
                         │                                ┌─┴─────────────────┤   │          │
                         │                                │ Mesh Instance 4   │◄──┘          │
                         │                                └─┬─────────────────┤              │
                         │                                  │ Input Uniform 5 │              │
                         │                                  ├─────────────────┤              │
                         │                                  │ Bin 1           ├──────────────┤
                         │                                ┌─┴─────────────────┤              │
                         │            Bin Index to Bin    │        ...        │              │
                         │            Metadata Index                                         │
                         │                                                                   │
                         │           │     ...      │                                        │
                         │           ├──────────────┤           Bin Metadata                 │
                         │           │ Bin Metadata │                                        │
                         │           │ Index 2      │         │          ...           │     │
                         │           ├──────────────┤       ┌─┴────────────────────────┤     │
                         └──────────►│ Bin Metadata ├──────►│ Bin 1                    ├─────┘
                                     │ Index 9      │       └─┬────────────────────────┤
                                     ├──────────────┤         │ Indirect Params Offset │
                                     │ Bin Metadata │         ├────────────────────────┤
                                     │ Index 4      │         │ Instance Count         │
                                     ├──────────────┤       ┌─┴────────────────────────┤
                                     │     ...      │       │ Bin 12                   │
                                                            └─┬────────────────────────┤
                                                              │          ...           │
```

**Generic Parameters:**
- BPI



## bevy_render::render_phase::RenderMultidrawableBatchSetGpuBuffers

*Struct*

The GPU buffers that go along with [`RenderMultidrawableBatchSet`].

The bin unpacking shader uses these in order to produce
`PreprocessWorkItem`s.

See the diagram in [`RenderMultidrawableBatchSet`] for a visual explanation
of this data structure.

**Fields:**
- `render_binned_mesh_instance_buffer: crate::render_resource::RawBufferVec<GpuRenderBinnedMeshInstance>` - A mapping from each binned mesh instance
- `bin_metadata_buffer: crate::render_resource::RawBufferVec<crate::batching::gpu_preprocessing::GpuBinMetadata>` - A mapping from each `RenderBinMetadataIndex` to the offset of its indirect draw
- `bin_index_to_bin_metadata_index_buffer: crate::render_resource::RawBufferVec<u32>` - A mapping from each `RenderBinIndex` to the associated bin metadata
- `fan_buffer: crate::render_resource::UninitBufferVec<u32>` - A temporary buffer used to store intermediate sums during the uniform



## bevy_render::render_phase::RenderMultidrawableBin

*Struct*

Information about each bin that the [`RenderMultidrawableBatchSet`]
maintains on the CPU.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_render::render_phase::SetItemPipeline

*Struct*

A [`RenderCommand`] that sets the pipeline for the [`CachedRenderPipelinePhaseItem`].

**Unit Struct**

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(item: &P, _view: (), _entity: Option<()>, pipeline_cache: SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_render::render_phase::SortedPhaseItem

*Trait*

Represents phase items that must be sorted. The `SortKey` specifies the
order that these items are drawn in. These are placed into a single array,
and the array as a whole is then sorted.

An example of a sorted phase item is `Transparent3d`, which must be sorted
back to front in order to correctly render with the painter's algorithm.

**Methods:**

- `SortKey`: The type used for ordering the items. The smallest values are drawn first.
- `sort_key`: Determines the order in which the items are drawn.
- `sort`: Sorts a slice of phase items into render order. Generally if the same type
- `recalculate_sort_keys`: Populates whatever internal fields are necessary in order to perform the
- `indexed`: Whether this phase item targets indexed meshes (those with both vertex



## bevy_render::render_phase::SortedRenderPhase

*Struct*

A collection of all items to be rendered that will be encoded to GPU
commands for a single render phase for a single view.

Each view (camera, or shadow-casting light, etc.) can have one or multiple render phases.
They are used to queue entities for rendering.
Multiple phases might be required due to different sorting/batching behaviors
(e.g. opaque: front to back, transparent: back to front) or because one phase depends on
the rendered texture of the previous phase (e.g. for screen-space reflections).
All [`PhaseItem`]s are then rendered using a single [`TrackedRenderPass`].
The render pass might be reused for multiple phases to reduce GPU overhead.

This flavor of render phase is used only for meshes that need to be sorted
back-to-front, such as transparent meshes. For items that don't need strict
sorting, [`BinnedRenderPhase`] is preferred, for performance.

**Generic Parameters:**
- I

**Fields:**
- `items: indexmap::IndexMap<(Entity, crate::sync_world::MainEntity), I, bevy_ecs::entity::EntityHash>` - The items within this [`SortedRenderPhase`].
- `transient_items: Vec<(Entity, crate::sync_world::MainEntity)>` - Items within this render phase that will be automatically removed after

**Methods:**

- `fn add_retained(self: & mut Self, item: I)` - Adds a [`PhaseItem`] to this render phase, which will persist between
- `fn add_transient(self: & mut Self, item: I)` - Adds a [`PhaseItem`] to this render phase, which will be automatically
- `fn remove(self: & mut Self, render_entity: Entity, main_entity: MainEntity)` - Removes the [`PhaseItem`] corresponding to the given main-world entity
- `fn clear(self: & mut Self)` - Removes all [`PhaseItem`]s from this render phase.
- `fn recalculate_sort_keys(self: & mut Self, view: &ExtractedView)` - Populates whatever internal fields are necessary in order to perform the
- `fn sort(self: & mut Self)` - Sorts all of its [`PhaseItem`]s.
- `fn iter_entities(self: &Self) -> impl Trait` - An [`Iterator`] through the associated [`Entity`] for each [`PhaseItem`] in order.
- `fn render<'w>(self: &Self, render_pass: & mut TrackedRenderPass<'w>, world: &'w World, view: Entity) -> Result<(), DrawError>` - Renders all of its [`PhaseItem`]s using their corresponding draw functions.
- `fn render_range<'w, impl RangeBounds<usize>>(self: &Self, render_pass: & mut TrackedRenderPass<'w>, world: &'w World, view: Entity, range: impl Trait) -> Result<(), DrawError>` - Renders all [`PhaseItem`]s in the provided `range` (based on their index in `self.items`) using their corresponding draw functions.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_render::render_phase::SortedRenderPhasePlugin

*Struct*

A convenient abstraction for adding all the systems necessary for a sorted
render phase to the render app.

This is the version used when the pipeline supports GPU preprocessing: e.g.
3D PBR meshes.

**Generic Parameters:**
- SPI
- GFBD

**Fields:**
- `debug_flags: crate::RenderDebugFlags` - Debugging flags that can optionally be set when constructing the renderer.

**Methods:**

- `fn new(debug_flags: RenderDebugFlags) -> Self`

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_render::render_phase::UNIFORM_ALLOCATION_WORKGROUP_SIZE

*Constant*: `u32`

The number of threads per workgroup in the `allocate_uniforms` shader.



## bevy_render::render_phase::UnbatchableBinnedEntities

*Struct*

Information about the unbatchable entities in a bin.

**Fields:**
- `entities: crate::sync_world::MainEntityHashMap<Entity>` - The entities.



## bevy_render::render_phase::ViewBinnedRenderPhases

*Struct*

Stores the rendering instructions for a single phase that uses bins in all
views.

They're cleared out every frame, but storing them in a resource like this
allows us to reuse allocations.

**Generic Parameters:**
- BPI

**Tuple Struct**: `(bevy_platform::collections::HashMap<crate::view::RetainedViewEntity, BinnedRenderPhase<BPI>>)`

**Methods:**

- `fn prepare_for_new_frame(self: & mut Self, retained_view_entity: RetainedViewEntity, gpu_preprocessing: GpuPreprocessingMode)`

**Traits:** Resource

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_render::render_phase::ViewSortedRenderPhases

*Struct*

Stores the rendering instructions for a single phase that sorts items in all
views.

They're cleared out every frame, but storing them in a resource like this
allows us to reuse allocations.

**Generic Parameters:**
- SPI

**Tuple Struct**: `(bevy_platform::collections::HashMap<crate::view::RetainedViewEntity, SortedRenderPhase<SPI>>)`

**Methods:**

- `fn prepare_for_new_frame(self: & mut Self, retained_view_entity: RetainedViewEntity)` - Ensures that a set of phases are present for the given

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_render::render_phase::sort_phase_system

*Function*

This system sorts the [`PhaseItem`]s of all [`SortedRenderPhase`]s of this
type.

```rust
fn sort_phase_system<I>(views: Query<&crate::view::ExtractedView>, render_phases: ResMut<ViewSortedRenderPhases<I>>)
```



