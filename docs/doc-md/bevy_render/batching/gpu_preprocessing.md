**bevy_render > batching > gpu_preprocessing**

# Module: batching::gpu_preprocessing

## Contents

**Structs**

- [`BatchedInstanceBuffers`](#batchedinstancebuffers) - The GPU buffers holding the data needed to render batches.
- [`BatchingPlugin`](#batchingplugin)
- [`BinUnpackingMetadataIndex`](#binunpackingmetadataindex) - The index of the metadata corresponding to one bin unpacking job in the
- [`BuildIndirectParametersMetadata`](#buildindirectparametersmetadata) - Metadata that describes how to dispatch the indirect parameters building
- [`GpuBinMetadata`](#gpubinmetadata) - Information about each bin in a batch set.
- [`GpuBinUnpackingMetadata`](#gpubinunpackingmetadata) - GPU-side information needed to unpack bins belonging to a single batch set.
- [`GpuOcclusionCullingWorkItemBuffers`](#gpuocclusioncullingworkitembuffers) - The work item buffers we use when GPU occlusion culling is in use.
- [`GpuPreprocessingSupport`](#gpupreprocessingsupport) - Records whether GPU preprocessing and/or GPU culling are supported on the
- [`GpuUniformAllocationMetadata`](#gpuuniformallocationmetadata) - Information needed to allocate `MeshUniform`s on the GPU.
- [`IndirectBatchSet`](#indirectbatchset) - A structure, shared between CPU and GPU, that holds the number of on-GPU
- [`IndirectParametersBuffers`](#indirectparametersbuffers) - The buffers containing all the information that indirect draw commands
- [`IndirectParametersBuffersSettings`](#indirectparametersbufferssettings) - Configuration for [`IndirectParametersBuffers`].
- [`IndirectParametersBuildJob`](#indirectparametersbuildjob) - A GPU type that specifies the range of batches that each
- [`IndirectParametersBuildJobs`](#indirectparametersbuildjobs) - A resource, part of the render world, that stores the GPU buffer that
- [`IndirectParametersIndexed`](#indirectparametersindexed) - The `wgpu` indirect parameters structure that specifies a GPU draw command.
- [`IndirectParametersMetadata`](#indirectparametersmetadata) - A structure, written and read on GPU, that records how many instances of
- [`IndirectParametersNonIndexed`](#indirectparametersnonindexed) - The `wgpu` indirect parameters structure that specifies a GPU draw command.
- [`InstanceInputUniformBuffer`](#instanceinputuniformbuffer) - Holds the GPU buffer of instance input data, which is the data about each
- [`LatePreprocessWorkItemIndirectParameters`](#latepreprocessworkitemindirectparameters) - A GPU-side data structure that stores the number of workgroups to dispatch
- [`MeshClassBuildIndirectParametersMetadata`](#meshclassbuildindirectparametersmetadata) - Metadata that describes how to dispatch the indirect parameters building
- [`MeshClassIndirectParametersBuffers`](#meshclassindirectparametersbuffers) - The buffers containing all the information that indirect draw commands use
- [`PhaseBatchedInstanceBuffers`](#phasebatchedinstancebuffers) - The GPU buffers holding the data needed to render batches for a single
- [`PhaseBuildIndirectParametersMetadata`](#phasebuildindirectparametersmetadata) - Metadata that describes how to dispatch the indirect parameters building
- [`PhaseIndirectParametersBuffers`](#phaseindirectparametersbuffers) - The buffers containing all the information that indirect draw commands use
- [`PreprocessWorkItem`](#preprocessworkitem) - One invocation of the preprocessing shader: i.e. one mesh instance in a
- [`PreviousInstanceInputUniformBuffer`](#previousinstanceinputuniformbuffer) - Stores the input uniforms for the previous frame.
- [`SceneUnpackingBuffers`](#sceneunpackingbuffers) - A resource, part of the render world, that holds all GPU buffers used for
- [`SceneUnpackingBuffersKey`](#sceneunpackingbufferskey) - A key used to look up the bin unpacking buffers for a specific phase of a
- [`SceneUnpackingJob`](#sceneunpackingjob) - CPU-side information needed to construct the bind groups and issue the
- [`UniformAllocationMetadataIndex`](#uniformallocationmetadataindex) - The index of the metadata corresponding to one uniform allocation job in the
- [`UntypedPhaseBatchedInstanceBuffers`](#untypedphasebatchedinstancebuffers) - The GPU buffers holding the data needed to render batches for a single
- [`UntypedPhaseIndirectParametersBuffers`](#untypedphaseindirectparametersbuffers) - The buffers containing all the information that indirect draw commands use
- [`ViewBuildIndirectParametersMetadata`](#viewbuildindirectparametersmetadata) - Metadata that describes how to dispatch the indirect parameters building
- [`ViewPhaseSceneUnpackingBuffers`](#viewphasesceneunpackingbuffers) - GPU buffers for the bin unpacking shader that are specific to each phase of

**Enums**

- [`GpuPreprocessingMode`](#gpupreprocessingmode) - The amount of GPU preprocessing (compute and indirect draw) that we do.
- [`PreprocessWorkItemBuffers`](#preprocessworkitembuffers) - The buffer of GPU preprocessing work items for a single view.

**Functions**

- [`batch_and_prepare_binned_render_phase`](#batch_and_prepare_binned_render_phase) - Creates batches for a render phase that uses bins.
- [`batch_and_prepare_sorted_render_phase`](#batch_and_prepare_sorted_render_phase) - Batch the items in a sorted render phase, when GPU instance buffer building
- [`clear_batched_gpu_instance_buffers`](#clear_batched_gpu_instance_buffers) - A system that runs early in extraction and clears out all the
- [`clear_indirect_parameters_buffers`](#clear_indirect_parameters_buffers)
- [`clear_scene_unpacking_buffers`](#clear_scene_unpacking_buffers) - Clears out the [`SceneUnpackingBuffers`] in preparation for a new frame.
- [`collect_buffers_for_phase`](#collect_buffers_for_phase) - A system that gathers up the per-phase GPU buffers and inserts them into the
- [`delete_old_work_item_buffers`](#delete_old_work_item_buffers) - A system that removes GPU preprocessing work item buffers that correspond to
- [`get_or_create_work_item_buffer`](#get_or_create_work_item_buffer) - Returns the set of work item buffers for the given view, first creating it
- [`init_work_item_buffers`](#init_work_item_buffers) - Initializes work item buffers for a phase in preparation for a new frame.
- [`prepare_indirect_parameters_build_jobs`](#prepare_indirect_parameters_build_jobs) - A system, part of the render world, that gathers up the batch ranges from
- [`write_batched_instance_buffers`](#write_batched_instance_buffers) - A system that writes all instance buffers to the GPU.
- [`write_binned_instance_buffers`](#write_binned_instance_buffers) - Writes the bin data for each render phase to the GPU.
- [`write_indirect_parameters_buffers`](#write_indirect_parameters_buffers)
- [`write_indirect_parameters_build_jobs`](#write_indirect_parameters_build_jobs) - A render-world system that writes the dynamic uniform buffer containing all

**Traits**

- [`BufferDataInput`](#bufferdatainput) - A trait that defines the data that we supply to the GPU for a single mesh
- [`MeshClassIndirectParameters`](#meshclassindirectparameters) - GPU-side indirect draw parameters for either indexed or non-indexed meshes.

---

## bevy_render::batching::gpu_preprocessing::BatchedInstanceBuffers

*Struct*

The GPU buffers holding the data needed to render batches.

For example, in the 3D PBR pipeline this holds `MeshUniform`s, which are the
`BD` type parameter in that mode.

We have a separate *buffer data input* type (`BDI`) here, which a compute
shader is expected to expand to the full buffer data (`BD`) type. GPU
uniform building is generally faster and uses less system RAM to VRAM bus
bandwidth, but only implemented for some pipelines (for example, not in the
2D pipeline at present) and only when compute shader is available.

**Generic Parameters:**
- BD
- BDI

**Fields:**
- `current_input_buffer: InstanceInputUniformBuffer<BDI>` - The uniform data inputs for the current frame.
- `previous_input_buffer: PreviousInstanceInputUniformBuffer<<BDI as >::Previous>` - The uniform data inputs for the previous frame.
- `phase_instance_buffers: bevy_utils::TypeIdHashMap<UntypedPhaseBatchedInstanceBuffers<BD>>` - The data needed to render buffers for each phase.

**Methods:**

- `fn new() -> Self` - Creates new buffers.
- `fn clear(self: & mut Self)` - Clears out the buffers in preparation for a new frame.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_render::batching::gpu_preprocessing::BatchingPlugin

*Struct*

**Fields:**
- `debug_flags: crate::RenderDebugFlags` - Debugging flags that can optionally be set when constructing the renderer.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
  - `fn finish(self: &Self, app: & mut App)`



## bevy_render::batching::gpu_preprocessing::BinUnpackingMetadataIndex

*Struct*

The index of the metadata corresponding to one bin unpacking job in the
[`SceneUnpackingBuffers::bin_unpacking_metadata`] buffer.

**Tuple Struct**: `(nonmax::NonMaxU32)`

**Methods:**

- `fn uniform_offset(self: &Self) -> u32` - Returns the byte offset within the

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_render::batching::gpu_preprocessing::BufferDataInput

*Trait*

A trait that defines the data that we supply to the GPU for a single mesh
instance (2D or 3D).

A compute shader is expected to expand this data to the full *buffer data*
type. See [`BatchedInstanceBuffers`] for more detail.

**Methods:**

- `Previous`: The type of the data that we supply for the GPU for the previous



## bevy_render::batching::gpu_preprocessing::BuildIndirectParametersMetadata

*Struct*

Metadata that describes how to dispatch the indirect parameters building
shader.

**Tuple Struct**: `(bevy_platform::collections::HashMap<crate::RetainedViewEntity, ViewBuildIndirectParametersMetadata>)`

**Traits:** Resource

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_render::batching::gpu_preprocessing::GpuBinMetadata

*Struct*

Information about each bin in a batch set.

This is maintained by the CPU and cached for bins that don't change from
frame to frame.

**Fields:**
- `indirect_parameters_offset: u32` - The index of the indirect parameters for this bin, relative to the first
- `bin_index: u32` - The index of the bin that this metadata corresponds to.
- `instance_count: u32` - The number of mesh instances in this bin.

**Traits:** Copy, Zeroable, ShaderSize, Pod

**Trait Implementations:**

- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut encase::private::Writer<B>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut encase::private::Reader<B>)`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut encase::private::Reader<B>) -> Self`



## bevy_render::batching::gpu_preprocessing::GpuBinUnpackingMetadata

*Struct*

GPU-side information needed to unpack bins belonging to a single batch set.

**Traits:** Pod, Copy, Zeroable, ShaderSize

**Trait Implementations:**

- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut encase::private::Reader<B>) -> Self`
- **Default**
  - `fn default() -> GpuBinUnpackingMetadata`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut encase::private::Writer<B>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut encase::private::Reader<B>)`



## bevy_render::batching::gpu_preprocessing::GpuOcclusionCullingWorkItemBuffers

*Struct*

The work item buffers we use when GPU occlusion culling is in use.

**Fields:**
- `late_indexed: crate::UninitBufferVec<PreprocessWorkItem>` - The buffer of work items corresponding to indexed meshes.
- `late_non_indexed: crate::UninitBufferVec<PreprocessWorkItem>` - The buffer of work items corresponding to non-indexed meshes.
- `late_indirect_parameters_indexed_offset: u32` - The offset into the
- `late_indirect_parameters_non_indexed_offset: u32` - The offset into the



## bevy_render::batching::gpu_preprocessing::GpuPreprocessingMode

*Enum*

The amount of GPU preprocessing (compute and indirect draw) that we do.

**Variants:**
- `None` - No GPU preprocessing is in use at all.
- `PreprocessingOnly` - GPU preprocessing is in use, but GPU culling isn't.
- `Culling` - Both GPU preprocessing and GPU culling are in use.

**Traits:** Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_render::batching::gpu_preprocessing::GpuPreprocessingSupport

*Struct*

Records whether GPU preprocessing and/or GPU culling are supported on the
device.

No GPU preprocessing is supported on WebGL because of the lack of compute
shader support.  GPU preprocessing is supported on DirectX 12, but due to [a
`wgpu` limitation] GPU culling is not.

[a `wgpu` limitation]: https://github.com/gfx-rs/wgpu/issues/2471

**Fields:**
- `max_supported_mode: GpuPreprocessingMode` - The maximum amount of GPU preprocessing available on this platform.

**Methods:**

- `fn is_available(self: &Self) -> bool` - Returns true if this GPU preprocessing support level isn't `None`.
- `fn min(self: &Self, mode: GpuPreprocessingMode) -> GpuPreprocessingMode` - Returns the given GPU preprocessing mode, capped to the current
- `fn is_culling_supported(self: &Self) -> bool` - Returns true if GPU culling is supported on this platform.

**Traits:** Resource, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **FromWorld**
  - `fn from_world(world: & mut World) -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_render::batching::gpu_preprocessing::GpuUniformAllocationMetadata

*Struct*

Information needed to allocate `MeshUniform`s on the GPU.

**Fields:**
- `batch_set_index: u32` - The index of this batch set in the `IndirectBatchSet` array.
- `bin_count: u32` - The number of bins (a.k.a. draws, a.k.a. batches) in this batch set.
- `first_indirect_parameters_index: u32` - The index of the first set of indirect parameters for this batch set.
- `first_output_mesh_uniform_index: u32` - The index of the first `MeshUniform` slot for this batch set.
- `pad: [u32; 60]` - Padding.

**Traits:** ShaderSize, Pod, Copy, Zeroable

**Trait Implementations:**

- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut encase::private::Reader<B>)`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut encase::private::Reader<B>) -> Self`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut encase::private::Writer<B>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_render::batching::gpu_preprocessing::IndirectBatchSet

*Struct*

A structure, shared between CPU and GPU, that holds the number of on-GPU
indirect draw commands for each *batch set*.

A *batch set* is a set of meshes that may be multi-drawn together.

If the current hardware and driver support `multi_draw_indirect_count`, the
indirect parameters building shader increments
[`Self::indirect_parameters_count`] as it generates indirect parameters. The
`multi_draw_indirect_count` command reads
[`Self::indirect_parameters_count`] in order to determine how many commands
belong to each batch set.

**Fields:**
- `indirect_parameters_count: u32` - The number of indirect parameter commands (i.e. batches) in this batch
- `indirect_parameters_base: u32` - The offset within the `IndirectParametersBuffers::indexed_data` or

**Traits:** Copy, Pod, Zeroable, ShaderSize

**Trait Implementations:**

- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut encase::private::Reader<B>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut encase::private::Writer<B>)`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut encase::private::Reader<B>)`



## bevy_render::batching::gpu_preprocessing::IndirectParametersBuffers

*Struct*

The buffers containing all the information that indirect draw commands
(`multi_draw_indirect`, `multi_draw_indirect_count`) use to draw the scene.

In addition to the indirect draw buffers themselves, this structure contains
the buffers that store [`IndirectParametersMetadata`], which are the
structures that culling writes to so that the indirect parameter building
pass can determine how many meshes are actually to be drawn.

These buffers will remain empty if indirect drawing isn't in use.

**Fields:**
- `buffers: bevy_utils::TypeIdHashMap<UntypedPhaseIndirectParametersBuffers>` - A mapping from a phase type ID to the indirect parameters buffers for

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



## bevy_render::batching::gpu_preprocessing::IndirectParametersBuffersSettings

*Struct*

Configuration for [`IndirectParametersBuffers`].

**Fields:**
- `allow_copies_from_indirect_parameter_buffers: bool` - If true, this sets the `COPY_SRC` flag on indirect draw parameters so

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_render::batching::gpu_preprocessing::IndirectParametersBuildJob

*Struct*

A GPU type that specifies the range of batches that each
`build_indirect_params` shader invocation is to process.

There's one `build_indirect_params` invocation per phase of each view.

**Fields:**
- `first_batch_index: u32` - The index of the first batch that this build operation is to process
- `last_batch_index: u32` - The index of the last batch that this build operation is to process

**Methods:**

- `fn new(batch_range: Range<u32>) -> Self` - Creates and returns a new [`IndirectParametersBuildJob`] for the given

**Traits:** Pod, Copy, Zeroable, ShaderSize

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut encase::private::Reader<B>) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut encase::private::Writer<B>)`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut encase::private::Reader<B>)`



## bevy_render::batching::gpu_preprocessing::IndirectParametersBuildJobs

*Struct*

A resource, part of the render world, that stores the GPU buffer that
specifies all the batch ranges that all invocations of the indirect
parameters building shader are to process.

This is a dynamic uniform buffer that stores instances of
[`IndirectParametersBuildJob`]. We could have used immediates instead of a
dynamic uniform buffer, but we want this to work on WebGPU, where immediate
support can't be guaranteed.

**Methods:**

- `fn buffer(self: &Self) -> Option<&Buffer>` - Returns the GPU buffer containing the jobs.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **FromWorld**
  - `fn from_world(world: & mut World) -> IndirectParametersBuildJobs`



## bevy_render::batching::gpu_preprocessing::IndirectParametersIndexed

*Struct*

The `wgpu` indirect parameters structure that specifies a GPU draw command.

This is the variant for indexed meshes. We generate the instances of this
structure in the `build_indirect_params.wgsl` compute shader.

**Fields:**
- `index_count: u32` - The number of indices that this mesh has.
- `instance_count: u32` - The number of instances we are to draw.
- `first_index: u32` - The offset of the first index for this mesh in the index buffer slab.
- `base_vertex: u32` - The offset of the first vertex for this mesh in the vertex buffer slab.
- `first_instance: u32` - The index of the first mesh instance in the `MeshUniform` buffer.

**Traits:** Zeroable, ShaderSize, Copy, Pod

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut encase::private::Writer<B>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut encase::private::Reader<B>)`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut encase::private::Reader<B>) -> Self`
- **MeshClassIndirectParameters**
  - `fn debug_label() -> &'static str`



## bevy_render::batching::gpu_preprocessing::IndirectParametersMetadata

*Struct*

A structure, written and read on GPU, that records how many instances of
each mesh are actually to be drawn.

The GPU mesh preprocessing shader increments the
[`Self::early_instance_count`] and [`Self::late_instance_count`] as it
determines that meshes are visible.  The indirect parameter building shader
reads this metadata in order to construct the indirect draw parameters.

Each batch will have one instance of this structure.

**Fields:**
- `base_output_index: u32` - The index of the first instance of this mesh in the array of
- `batch_set_index: u32` - The index of the batch set that this batch belongs to in the
- `mesh_index: u32` - The index of the first mesh in this batch in the array of
- `early_instance_count: u32` - The number of instances that were judged visible last frame.
- `late_instance_count: u32` - The number of instances that have been judged potentially visible this

**Traits:** Zeroable, ShaderSize, Copy, Pod

**Trait Implementations:**

- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut encase::private::Reader<B>)`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut encase::private::Reader<B>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut encase::private::Writer<B>)`



## bevy_render::batching::gpu_preprocessing::IndirectParametersNonIndexed

*Struct*

The `wgpu` indirect parameters structure that specifies a GPU draw command.

This is the variant for non-indexed meshes. We generate the instances of
this structure in the `build_indirect_params.wgsl` compute shader.

**Fields:**
- `vertex_count: u32` - The number of vertices that this mesh has.
- `instance_count: u32` - The number of instances we are to draw.
- `base_vertex: u32` - The offset of the first vertex for this mesh in the vertex buffer slab.
- `first_instance: u32` - The index of the first mesh instance in the `Mesh` buffer.

**Traits:** Copy, Pod, Zeroable, ShaderSize

**Trait Implementations:**

- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut encase::private::Reader<B>) -> Self`
- **MeshClassIndirectParameters**
  - `fn debug_label() -> &'static str`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut encase::private::Writer<B>)`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut encase::private::Reader<B>)`



## bevy_render::batching::gpu_preprocessing::InstanceInputUniformBuffer

*Struct*

Holds the GPU buffer of instance input data, which is the data about each
mesh instance that the CPU provides.

`BDI` is the *buffer data input* type, which the GPU mesh preprocessing
shader is expected to expand to the full *buffer data* type.

**Generic Parameters:**
- BDI

**Methods:**

- `fn new() -> InstanceInputUniformBuffer<BDI>` - Creates a new, empty buffer.
- `fn clear(self: & mut Self)` - Clears the buffer and entity list out.
- `fn buffer(self: &Self) -> &AtomicSparseBufferVec<BDI>` - Returns the [`AtomicSparseBufferVec`] corresponding to this input
- `fn add(self: & mut Self, element: BDI) -> u32` - Adds a new piece of buffered data to the uniform buffer and returns its
- `fn remove(self: & mut Self, uniform_index: u32)` - Removes a piece of buffered data from the uniform buffer.
- `fn get(self: &Self, uniform_index: u32) -> Option<BDI>` - Returns the piece of buffered data at the given index.
- `fn get_unchecked(self: &Self, uniform_index: u32) -> BDI` - Returns the piece of buffered data at the given index.
- `fn set(self: &Self, uniform_index: u32, element: BDI)` - Stores a piece of buffered data at the given index.
- `fn ensure_nonempty(self: & mut Self)`
- `fn len(self: &Self) -> usize` - Returns the number of instances in this buffer.
- `fn is_empty(self: &Self) -> bool` - Returns true if this buffer has no instances or false if it contains any
- `fn into_buffer(self: Self) -> AtomicSparseBufferVec<BDI>` - Consumes this [`InstanceInputUniformBuffer`] and returns the raw buffer

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_render::batching::gpu_preprocessing::LatePreprocessWorkItemIndirectParameters

*Struct*

A GPU-side data structure that stores the number of workgroups to dispatch
for the second phase of GPU occlusion culling.

The late mesh preprocessing phase checks meshes that weren't visible frame
to determine if they're potentially visible this frame.

**Traits:** Pod, Copy, ShaderSize, Zeroable

**Trait Implementations:**

- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut encase::private::Reader<B>)`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut encase::private::Reader<B>) -> Self`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut encase::private::Writer<B>)`
- **Default**
  - `fn default() -> LatePreprocessWorkItemIndirectParameters`



## bevy_render::batching::gpu_preprocessing::MeshClassBuildIndirectParametersMetadata

*Struct*

Metadata that describes how to dispatch the indirect parameters building
shader for a single combination of render phase, view, and mesh class
(indexed or non-indexed).

**Fields:**
- `uniform_offset: u32` - The offset of the [`IndirectParametersBuildJob`] that describes the
- `batch_count: u32` - The number of batches that this phase must prepare.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_render::batching::gpu_preprocessing::MeshClassIndirectParameters

*Trait*

GPU-side indirect draw parameters for either indexed or non-indexed meshes.

**Methods:**

- `debug_label`: Either the string "indexed" or "non-indexed".



## bevy_render::batching::gpu_preprocessing::MeshClassIndirectParametersBuffers

*Struct*

The buffers containing all the information that indirect draw commands use
to draw the scene, for a single mesh class (indexed or non-indexed), for a
single phase.

**Generic Parameters:**
- IP

**Methods:**

- `fn data_buffer(self: &Self) -> Option<&Buffer>` - Returns the GPU buffer that stores the indirect draw parameters for
- `fn metadata_buffer(self: &Self) -> Option<&Buffer>` - Returns the GPU buffer that holds the GPU-constructed data used to
- `fn batch_sets_buffer(self: &Self) -> Option<&Buffer>` - Returns the GPU buffer that holds the number of indirect draw commands
- `fn set(self: & mut Self, index: u32, value: IndirectParametersMetadata)` - Sets the [`IndirectParametersMetadata`] for the mesh at the given index.
- `fn batch_count(self: &Self) -> usize` - Returns the number of batches corresponding to meshes that are currently
- `fn clear(self: & mut Self)` - Clears out all the buffers in preparation for a new frame.



## bevy_render::batching::gpu_preprocessing::PhaseBatchedInstanceBuffers

*Struct*

The GPU buffers holding the data needed to render batches for a single
phase.

These are split out per phase so that we can run the phases in parallel.
This is the version of the structure that has a type parameter, which
enables Bevy's scheduler to run the batching operations for the different
phases in parallel.

See the documentation for [`BatchedInstanceBuffers`] for more information.

**Generic Parameters:**
- PI
- BD

**Fields:**
- `buffers: UntypedPhaseBatchedInstanceBuffers<BD>` - The buffers for this phase.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_render::batching::gpu_preprocessing::PhaseBuildIndirectParametersMetadata

*Struct*

Metadata that describes how to dispatch the indirect parameters building
shader for a single render phase in a single view.

**Fields:**
- `indexed: Vec<MeshClassBuildIndirectParametersMetadata>` - Metadata that describes how to dispatch the indirect parameters building
- `non_indexed: Vec<MeshClassBuildIndirectParametersMetadata>` - Metadata that describes how to dispatch the indirect parameters building

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_render::batching::gpu_preprocessing::PhaseIndirectParametersBuffers

*Struct*

The buffers containing all the information that indirect draw commands use
to draw the scene, for a single phase.

This is the version of the structure that has a type parameter, so that the
batching for different phases can run in parallel.

See the [`IndirectParametersBuffers`] documentation for more information.

**Generic Parameters:**
- PI

**Fields:**
- `buffers: UntypedPhaseIndirectParametersBuffers` - The indirect draw buffers for the phase.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **FromWorld**
  - `fn from_world(world: & mut World) -> Self`



## bevy_render::batching::gpu_preprocessing::PreprocessWorkItem

*Struct*

One invocation of the preprocessing shader: i.e. one mesh instance in a
view.

**Fields:**
- `input_index: u32` - The index of the batch input data in the input buffer that the shader
- `output_or_indirect_parameters_index: u32` - In direct mode, the index of the mesh uniform; in indirect mode, the

**Traits:** Zeroable, ShaderSize, Copy, Pod

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut encase::private::Writer<B>)`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut encase::private::Reader<B>)`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut encase::private::Reader<B>) -> Self`



## bevy_render::batching::gpu_preprocessing::PreprocessWorkItemBuffers

*Enum*

The buffer of GPU preprocessing work items for a single view.

**Variants:**
- `Direct(crate::RawBufferVec<PreprocessWorkItem>)` - The work items we use if we aren't using indirect drawing.
- `Indirect{ indexed: crate::PartialBufferVec<PreprocessWorkItem>, non_indexed: crate::PartialBufferVec<PreprocessWorkItem>, gpu_occlusion_culling: Option<GpuOcclusionCullingWorkItemBuffers> }` - The buffer of work items we use if we are using indirect drawing.

**Methods:**

- `fn push(self: & mut Self, indexed: bool, preprocess_work_item: PreprocessWorkItem)` - Adds a new work item to the appropriate buffer.
- `fn clear(self: & mut Self)` - Clears out the GPU work item buffers in preparation for a new frame.



## bevy_render::batching::gpu_preprocessing::PreviousInstanceInputUniformBuffer

*Struct*

Stores the input uniforms for the previous frame.

This doesn't use a sparse buffer because it's cleared out every frame and
only ever pushed onto. The length is stored in an atomic field, so multiple
threads can push simultaneously.

The [`AtomicRawBufferVec`] serves as a backing store only. We reserve a
large size, enough to hold all push operations that could possibly occur on
the worker threads, and only synchronize the changed portion of the buffer
to the GPU on each frame.

**Generic Parameters:**
- BPDI

**Methods:**

- `fn new() -> PreviousInstanceInputUniformBuffer<BPDI>` - Creates a new, empty buffer.
- `fn clear(self: & mut Self)` - Clears out the buffer in preparation for a new frame.
- `fn reserve(self: & mut Self, capacity: u32)` - Pre-allocates capacity for concurrent [`Self::push`] calls.
- `fn push(self: &Self, value: BPDI) -> u32` - Appends a value and returns its index. Thread-safe.
- `fn ensure_nonempty(self: & mut Self)` - Pushes a dummy element onto the backing store of this buffer, if this
- `fn buffer(self: &Self) -> Option<&Buffer>` - Returns the GPU buffer, if allocated.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_render::batching::gpu_preprocessing::SceneUnpackingBuffers

*Struct*

A resource, part of the render world, that holds all GPU buffers used for
the bin unpacking and uniform allocation shaders.

**Fields:**
- `uniform_allocation_metadata: crate::RawBufferVec<GpuUniformAllocationMetadata>` - A buffer containing all the uniforms needed to run the uniform
- `bin_unpacking_metadata: crate::RawBufferVec<GpuBinUnpackingMetadata>` - A buffer containing all the uniforms needed to run the bin unpacking
- `view_phase_buffers: bevy_platform::collections::HashMap<SceneUnpackingBuffersKey, ViewPhaseSceneUnpackingBuffers>` - Per-view-phase buffers for the bin unpacking shader.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_render::batching::gpu_preprocessing::SceneUnpackingBuffersKey

*Struct*

A key used to look up the bin unpacking buffers for a specific phase of a
specific view.

**Fields:**
- `phase: core::any::TypeId` - The ID of the phase.
- `view: crate::RetainedViewEntity` - The entity ID of the view.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## bevy_render::batching::gpu_preprocessing::SceneUnpackingJob

*Struct*

CPU-side information needed to construct the bind groups and issue the
dispatch for the `unpack_bins` and `allocate_uniforms` shaders, for a single
batch set.

Because those two shaders are always invoked together, we combine the
information together for efficiency's sake.

**Fields:**
- `render_binned_mesh_instance_buffer: crate::Buffer` - The GPU buffer of `GpuRenderBinnedMeshInstance`s corresponding to the
- `bin_metadata_buffer: crate::Buffer` - The GPU buffer that stores various metadata for each bin, including the
- `fan_buffer: crate::Buffer` - A temporary GPU buffer that stores the mesh uniform index of the last
- `bin_index_to_bin_metadata_index_buffer: crate::Buffer` - A GPU buffer that maps the stable index of each bin to the index of the
- `bin_unpacking_metadata_index: BinUnpackingMetadataIndex` - The index of this batch set's [`GpuBinUnpackingMetadata`] in the
- `uniform_allocation_metadata_index: UniformAllocationMetadataIndex` - The index of this batch set's [`GpuUniformAllocationMetadata`] in the
- `mesh_instance_count: u32` - The total number of mesh instances in this batch set.
- `bin_count: u32` - The total number of bins (i.e. draws, i.e. separate meshes) in this



## bevy_render::batching::gpu_preprocessing::UniformAllocationMetadataIndex

*Struct*

The index of the metadata corresponding to one uniform allocation job in the
[`SceneUnpackingBuffers::uniform_allocation_metadata`] buffer.

**Tuple Struct**: `(nonmax::NonMaxU32)`

**Methods:**

- `fn uniform_offset(self: &Self) -> u32` - Returns the byte offset within the

**Traits:** Copy

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_render::batching::gpu_preprocessing::UntypedPhaseBatchedInstanceBuffers

*Struct*

The GPU buffers holding the data needed to render batches for a single
phase, without a type parameter for that phase.

Since this structure doesn't have a type parameter, it can be placed in
[`BatchedInstanceBuffers::phase_instance_buffers`].

**Generic Parameters:**
- BD

**Fields:**
- `data_buffer: crate::UninitBufferVec<BD>` - A storage area for the buffer data that the GPU compute shader is
- `work_item_buffers: bevy_platform::collections::HashMap<crate::RetainedViewEntity, PreprocessWorkItemBuffers>` - The index of the buffer data in the current input buffer that
- `late_indexed_indirect_parameters_buffer: crate::RawBufferVec<LatePreprocessWorkItemIndirectParameters>` - A buffer that holds the number of indexed meshes that weren't visible in
- `late_non_indexed_indirect_parameters_buffer: crate::RawBufferVec<LatePreprocessWorkItemIndirectParameters>` - A buffer that holds the number of non-indexed meshes that weren't

**Methods:**

- `fn new() -> Self`
- `fn instance_data_binding(self: &Self) -> Option<BindingResource>` - Returns the binding of the buffer that contains the per-instance data.
- `fn clear(self: & mut Self)` - Clears out the buffers in preparation for a new frame.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_render::batching::gpu_preprocessing::UntypedPhaseIndirectParametersBuffers

*Struct*

The buffers containing all the information that indirect draw commands use
to draw the scene, for a single phase.

This is the version of the structure that doesn't have a type parameter, so
that it can be inserted into [`IndirectParametersBuffers::buffers`]

See the [`IndirectParametersBuffers`] documentation for more information.

**Fields:**
- `indexed: MeshClassIndirectParametersBuffers<IndirectParametersIndexed>` - Information that indirect draw commands use to draw indexed meshes in
- `non_indexed: MeshClassIndirectParametersBuffers<IndirectParametersNonIndexed>` - Information that indirect draw commands use to draw non-indexed meshes

**Methods:**

- `fn new(allow_copies_from_indirect_parameter_buffers: bool) -> UntypedPhaseIndirectParametersBuffers` - Creates the indirect parameters buffers.
- `fn allocate(self: & mut Self, indexed: bool, count: u32) -> u32` - Reserves space for `count` new batches.
- `fn batch_set_count(self: &Self, indexed: bool) -> usize` - Returns the number of batch sets currently allocated.
- `fn add_batch_set(self: & mut Self, indexed: bool, retained_view_entity: &RetainedViewEntity, indirect_parameters_range: Range<u32>)` - Adds a new batch set to `Self::indexed_batch_sets` or
- `fn get_next_batch_set_index(self: &Self, indexed: bool) -> Option<NonMaxU32>` - Returns the index that a newly-added batch set will have.
- `fn clear(self: & mut Self)` - Clears out the buffers in preparation for a new frame.



## bevy_render::batching::gpu_preprocessing::ViewBuildIndirectParametersMetadata

*Struct*

Metadata that describes how to dispatch the indirect parameters building
shader for a single view.

The embedded [`TypeIdHashMap`] maps the type ID of a render phase to the
indirect parameters building metadata for that phase.

**Tuple Struct**: `(bevy_utils::TypeIdHashMap<PhaseBuildIndirectParametersMetadata>)`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_render::batching::gpu_preprocessing::ViewPhaseSceneUnpackingBuffers

*Struct*

GPU buffers for the bin unpacking shader that are specific to each phase of
each view.

**Fields:**
- `indexed_unpacking_jobs: Vec<SceneUnpackingJob>` - Metadata that describes each unpacking job, specific to indexed meshes.
- `non_indexed_unpacking_jobs: Vec<SceneUnpackingJob>` - Metadata that describes each unpacking job, specific to non-indexed

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_render::batching::gpu_preprocessing::batch_and_prepare_binned_render_phase

*Function*

Creates batches for a render phase that uses bins.

```rust
fn batch_and_prepare_binned_render_phase<BPI, GFBD>(phase_batched_instance_buffers: bevy_ecs::ResMut<PhaseBatchedInstanceBuffers<BPI, <GFBD as >::BufferData>>, phase_indirect_parameters_buffers: bevy_ecs::ResMut<PhaseIndirectParametersBuffers<BPI>>, binned_render_phases: bevy_ecs::ResMut<crate::ViewBinnedRenderPhases<BPI>>, views: bevy_ecs::Query<(&crate::ExtractedView, bevy_ecs::Has<crate::NoIndirectDrawing>, bevy_ecs::Has<crate::occlusion_culling::OcclusionCulling>), bevy_ecs::With<crate::ExtractedView>>, param: bevy_ecs::StaticSystemParam<<GFBD as >::Param>)
```



## bevy_render::batching::gpu_preprocessing::batch_and_prepare_sorted_render_phase

*Function*

Batch the items in a sorted render phase, when GPU instance buffer building
is in use. This means comparing metadata needed to draw each phase item and
trying to combine the draws into a batch.

```rust
fn batch_and_prepare_sorted_render_phase<I, GFBD>(phase_batched_instance_buffers: bevy_ecs::ResMut<PhaseBatchedInstanceBuffers<I, <GFBD as >::BufferData>>, phase_indirect_parameters_buffers: bevy_ecs::ResMut<PhaseIndirectParametersBuffers<I>>, sorted_render_phases: bevy_ecs::ResMut<crate::ViewSortedRenderPhases<I>>, views: bevy_ecs::Query<(&crate::ExtractedView, bevy_ecs::Has<crate::NoIndirectDrawing>, bevy_ecs::Has<crate::occlusion_culling::OcclusionCulling>)>, system_param_item: bevy_ecs::StaticSystemParam<<GFBD as >::Param>)
```



## bevy_render::batching::gpu_preprocessing::clear_batched_gpu_instance_buffers

*Function*

A system that runs early in extraction and clears out all the
[`BatchedInstanceBuffers`] for the frame.

We have to run this during extraction because, if GPU preprocessing is in
use, the extraction phase will write to the mesh input uniform buffers
directly, so the buffers need to be cleared before then.

```rust
fn clear_batched_gpu_instance_buffers<GFBD>(gpu_batched_instance_buffers: Option<bevy_ecs::ResMut<BatchedInstanceBuffers<<GFBD as >::BufferData, <GFBD as >::BufferInputData>>>)
```



## bevy_render::batching::gpu_preprocessing::clear_indirect_parameters_buffers

*Function*

```rust
fn clear_indirect_parameters_buffers(indirect_parameters_buffers: bevy_ecs::ResMut<IndirectParametersBuffers>)
```



## bevy_render::batching::gpu_preprocessing::clear_scene_unpacking_buffers

*Function*

Clears out the [`SceneUnpackingBuffers`] in preparation for a new frame.

```rust
fn clear_scene_unpacking_buffers(scene_unpacking_buffers: bevy_ecs::ResMut<SceneUnpackingBuffers>)
```



## bevy_render::batching::gpu_preprocessing::collect_buffers_for_phase

*Function*

A system that gathers up the per-phase GPU buffers and inserts them into the
[`BatchedInstanceBuffers`] and [`IndirectParametersBuffers`] tables.

This runs after the [`batch_and_prepare_binned_render_phase`] or
[`batch_and_prepare_sorted_render_phase`] systems. It takes the per-phase
[`PhaseBatchedInstanceBuffers`] and [`PhaseIndirectParametersBuffers`]
resources and inserts them into the global [`BatchedInstanceBuffers`] and
[`IndirectParametersBuffers`] tables.

This system exists so that the [`batch_and_prepare_binned_render_phase`] and
[`batch_and_prepare_sorted_render_phase`] can run in parallel with one
another. If those two systems manipulated [`BatchedInstanceBuffers`] and
[`IndirectParametersBuffers`] directly, then they wouldn't be able to run in
parallel.

```rust
fn collect_buffers_for_phase<PI, GFBD>(phase_batched_instance_buffers: bevy_ecs::ResMut<PhaseBatchedInstanceBuffers<PI, <GFBD as >::BufferData>>, phase_indirect_parameters_buffers: bevy_ecs::ResMut<PhaseIndirectParametersBuffers<PI>>, batched_instance_buffers: bevy_ecs::ResMut<BatchedInstanceBuffers<<GFBD as >::BufferData, <GFBD as >::BufferInputData>>, indirect_parameters_buffers: bevy_ecs::ResMut<IndirectParametersBuffers>, indirect_parameters_buffers_settings: bevy_ecs::Res<IndirectParametersBuffersSettings>)
```



## bevy_render::batching::gpu_preprocessing::delete_old_work_item_buffers

*Function*

A system that removes GPU preprocessing work item buffers that correspond to
deleted [`ExtractedView`]s.

This is a separate system from [`clear_batched_gpu_instance_buffers`]
because [`ExtractedView`]s aren't created until after the extraction phase
is completed.

```rust
fn delete_old_work_item_buffers<GFBD>(gpu_batched_instance_buffers: bevy_ecs::ResMut<BatchedInstanceBuffers<<GFBD as >::BufferData, <GFBD as >::BufferInputData>>, extracted_views: bevy_ecs::Query<&crate::ExtractedView>)
```



## bevy_render::batching::gpu_preprocessing::get_or_create_work_item_buffer

*Function*

Returns the set of work item buffers for the given view, first creating it
if necessary.

Bevy uses work item buffers to tell the mesh preprocessing compute shader
which meshes are to be drawn.

You may need to call this function if you're implementing your own custom
render phases. See the `specialized_mesh_pipeline` example.

```rust
fn get_or_create_work_item_buffer<'a, I>(work_item_buffers: &'a  mut bevy_platform::collections::HashMap<crate::RetainedViewEntity, PreprocessWorkItemBuffers>, view: crate::RetainedViewEntity, no_indirect_drawing: bool, enable_gpu_occlusion_culling: bool) -> &'a  mut PreprocessWorkItemBuffers
```



## bevy_render::batching::gpu_preprocessing::init_work_item_buffers

*Function*

Initializes work item buffers for a phase in preparation for a new frame.

```rust
fn init_work_item_buffers(work_item_buffers: & mut PreprocessWorkItemBuffers, late_indexed_indirect_parameters_buffer: & mut crate::RawBufferVec<LatePreprocessWorkItemIndirectParameters>, late_non_indexed_indirect_parameters_buffer: & mut crate::RawBufferVec<LatePreprocessWorkItemIndirectParameters>)
```



## bevy_render::batching::gpu_preprocessing::prepare_indirect_parameters_build_jobs

*Function*

A system, part of the render world, that gathers up the batch ranges from
[`IndirectParametersBuffers`] and prepares the
[`BuildIndirectParametersMetadata`] that describes the range of batches that
each indirect parameters building shader invocation is to process.

```rust
fn prepare_indirect_parameters_build_jobs(build_indirect_parameters_metadata: bevy_ecs::ResMut<BuildIndirectParametersMetadata>, indirect_parameters_build_jobs: bevy_ecs::ResMut<IndirectParametersBuildJobs>, indirect_parameters_buffers: bevy_ecs::Res<IndirectParametersBuffers>)
```



## bevy_render::batching::gpu_preprocessing::write_batched_instance_buffers

*Function*

A system that writes all instance buffers to the GPU.

```rust
fn write_batched_instance_buffers<GFBD>(render_device: bevy_ecs::Res<crate::RenderDevice>, render_queue: bevy_ecs::Res<crate::RenderQueue>, gpu_array_buffer: bevy_ecs::ResMut<BatchedInstanceBuffers<<GFBD as >::BufferData, <GFBD as >::BufferInputData>>, pipeline_cache: bevy_ecs::Res<crate::PipelineCache>, bin_unpacking_buffers: bevy_ecs::ResMut<SceneUnpackingBuffers>, sparse_buffer_update_jobs: bevy_ecs::ResMut<crate::SparseBufferUpdateJobs>, sparse_buffer_update_bind_groups: bevy_ecs::ResMut<crate::SparseBufferUpdateBindGroups>, sparse_buffer_update_pipelines: bevy_ecs::Res<crate::SparseBufferUpdatePipelines>)
```



## bevy_render::batching::gpu_preprocessing::write_binned_instance_buffers

*Function*

Writes the bin data for each render phase to the GPU.

The bin data consists of the IDs of the mesh instances, as well as the
metadata needed for the `unpack_bins` shader to unpack them.

```rust
fn write_binned_instance_buffers<BPI, GFBD>(views: bevy_ecs::Query<&crate::ExtractedView>, view_binned_render_phases: bevy_ecs::ResMut<crate::ViewBinnedRenderPhases<BPI>>, bin_unpacking_buffers: bevy_ecs::ResMut<SceneUnpackingBuffers>, render_device: bevy_ecs::Res<crate::RenderDevice>, render_queue: bevy_ecs::Res<crate::RenderQueue>)
```



## bevy_render::batching::gpu_preprocessing::write_indirect_parameters_buffers

*Function*

```rust
fn write_indirect_parameters_buffers(render_device: bevy_ecs::Res<crate::RenderDevice>, render_queue: bevy_ecs::Res<crate::RenderQueue>, indirect_parameters_buffers: bevy_ecs::ResMut<IndirectParametersBuffers>)
```



## bevy_render::batching::gpu_preprocessing::write_indirect_parameters_build_jobs

*Function*

A render-world system that writes the dynamic uniform buffer containing all
[`IndirectParametersBuildJob`]s to the GPU.

```rust
fn write_indirect_parameters_build_jobs(render_device: bevy_ecs::Res<crate::RenderDevice>, render_queue: bevy_ecs::Res<crate::RenderQueue>, indirect_parameters_build_jobs: bevy_ecs::ResMut<IndirectParametersBuildJobs>)
```



