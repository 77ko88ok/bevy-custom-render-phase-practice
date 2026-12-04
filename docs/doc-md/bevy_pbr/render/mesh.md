**bevy_pbr > render > mesh**

# Module: render::mesh

## Contents

**Structs**

- [`DrawMesh`](#drawmesh)
- [`MeshBatchSetCompareData`](#meshbatchsetcomparedata) - Data that must be identical for meshes to be multi-drawn together.
- [`MeshBindGroupPair`](#meshbindgrouppair)
- [`MeshCullingData`](#meshcullingdata) - Information about each mesh instance needed to cull it on GPU.
- [`MeshCullingDataBlob`](#meshcullingdatablob)
- [`MeshCullingDataBuffer`](#meshcullingdatabuffer) - A GPU buffer that holds the information needed to cull meshes on GPU.
- [`MeshExtractionSystems`](#meshextractionsystems) - A [`SystemSet`] that encompasses both [`extract_meshes_for_cpu_building`]
- [`MeshFlags`](#meshflags) - Various flags and tightly-packed values on a mesh.
- [`MeshInputUniform`](#meshinputuniform) - Information that has to be transferred from CPU to GPU in order to produce
- [`MeshInputUniformBlob`](#meshinputuniformblob)
- [`MeshMorphTargetStorageBindGroups`](#meshmorphtargetstoragebindgroups) - The bind groups associated with a single morph displacements slab.
- [`MeshPhaseBindGroups`](#meshphasebindgroups) - The bind groups for meshes currently loaded.
- [`MeshPipeline`](#meshpipeline) - All data needed to construct a pipeline for rendering 3D meshes.
- [`MeshPipelineKey`](#meshpipelinekey)
- [`MeshPipelineSystems`](#meshpipelinesystems)
- [`MeshRenderPlugin`](#meshrenderplugin) - Provides support for rendering 3D meshes.
- [`MeshTransforms`](#meshtransforms)
- [`MeshUniform`](#meshuniform)
- [`MeshesToReextractNextFrame`](#meshestoreextractnextframe) - Holds a list of meshes that couldn't be extracted this frame because their
- [`PreviousMeshInputUniform`](#previousmeshinputuniform) - Per-mesh-instance data that we retain from the previous frame.
- [`PreviousMeshInputUniformBlob`](#previousmeshinputuniformblob)
- [`RenderGpuCulledEntities`](#rendergpuculledentities) - A resource, part of the render world, that stores all entities that are
- [`RenderMeshInstanceCpu`](#rendermeshinstancecpu) - CPU data that the render world keeps for each entity, when *not* using GPU
- [`RenderMeshInstanceFlags`](#rendermeshinstanceflags) - Various useful flags for [`RenderMeshInstance`]s.
- [`RenderMeshInstanceGpu`](#rendermeshinstancegpu) - CPU data that the render world needs to keep for each entity that contains a
- [`RenderMeshInstanceGpuBuilder`](#rendermeshinstancegpubuilder) - Information that is gathered during the parallel portion of mesh extraction
- [`RenderMeshInstanceGpuFlat`](#rendermeshinstancegpuflat) - Data in [`RenderMeshInstanceGpu`] that's both specific to the GPU
- [`RenderMeshInstanceGpuFlatBlob`](#rendermeshinstancegpuflatblob)
- [`RenderMeshInstanceGpuPrepared`](#rendermeshinstancegpuprepared) - Data needed to construct the [`RenderMeshInstanceGpu`] for a mesh instance.
- [`RenderMeshInstanceGpuQueues`](#rendermeshinstancegpuqueues) - The per-thread queues containing mesh instances, populated during the
- [`RenderMeshInstanceShared`](#rendermeshinstanceshared) - CPU data that the render world needs to keep about each entity that contains
- [`RenderMeshInstanceSharedFlat`](#rendermeshinstancesharedflat) - The thread-safe POD that's stored for each mesh, common to both the CPU and
- [`RenderMeshInstanceSharedFlatBlob`](#rendermeshinstancesharedflatblob)
- [`RenderMeshInstancesCpu`](#rendermeshinstancescpu) - Information that the render world keeps about each entity that contains a
- [`RenderMeshInstancesGpu`](#rendermeshinstancesgpu) - Information that the render world keeps about each entity that contains a
- [`RenderMeshQueueData`](#rendermeshqueuedata) - Data that [`crate::material::queue_material_meshes`] and similar systems
- [`SetMeshBindGroup`](#setmeshbindgroup)
- [`SetMeshViewBindGroup`](#setmeshviewbindgroup)
- [`SetMeshViewBindingArrayBindGroup`](#setmeshviewbindingarraybindgroup)
- [`SetMeshViewEmptyBindGroup`](#setmeshviewemptybindgroup)
- [`ViewKeyCache`](#viewkeycache) - This resource caches [`MeshPipelineKey`]s for each view with pre-enabled features needed to properly

**Enums**

- [`MeshBindGroups`](#meshbindgroups) - All bind groups for meshes currently loaded.
- [`MeshMorphBindGroupKey`](#meshmorphbindgroupkey) - Data related to morph targets that we need in order to look up the bind
- [`MeshMorphTargetBindGroups`](#meshmorphtargetbindgroups) - Stores bind groups for each mesh with morph targets.
- [`RenderMeshInstanceGpuQueue`](#rendermeshinstancegpuqueue) - The per-thread queues used during [`extract_meshes_for_gpu_building`].
- [`RenderMeshInstances`](#rendermeshinstances) - Information that the render world keeps about each entity that contains a

**Functions**

- [`build_dummy_white_gpu_image`](#build_dummy_white_gpu_image) - A 1x1x1 'all 1.0' texture to use as a dummy texture in place of optional [`crate::pbr_material::StandardMaterial`] textures
- [`check_views_need_specialization`](#check_views_need_specialization)
- [`collect_gpu_culled_meshes`](#collect_gpu_culled_meshes) - Transfers entities from [`RenderGpuCulledEntities`] to the
- [`collect_meshes_for_gpu_building`](#collect_meshes_for_gpu_building) - Creates the [`RenderMeshInstanceGpu`]s and [`MeshInputUniform`]s when GPU
- [`extract_meshes_for_cpu_building`](#extract_meshes_for_cpu_building) - Extracts meshes from the main world into the render world, populating the
- [`extract_meshes_for_gpu_building`](#extract_meshes_for_gpu_building) - Extracts meshes from the main world to thread-local buffers in the render
- [`get_image_texture`](#get_image_texture)
- [`prepare_mesh_bind_groups`](#prepare_mesh_bind_groups) - Creates the per-mesh bind groups for each type of mesh and each phase.
- [`set_mesh_motion_vector_flags`](#set_mesh_motion_vector_flags) - A system that sets the [`RenderMeshInstanceFlags`] for each mesh based on
- [`setup_morph_and_skinning_defs`](#setup_morph_and_skinning_defs)

**Constants**

- [`MESH_PIPELINE_VIEW_LAYOUT_SAFE_MAX_TEXTURES`](#mesh_pipeline_view_layout_safe_max_textures) - How many textures are allowed in the view bind group layout (`@group(0)`) before

---

## bevy_pbr::render::mesh::DrawMesh

*Struct*

**Unit Struct**

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(item: &P, has_preprocess_bind_group: ROQueryItem<<Self as >::ViewQuery>, _item_query: Option<()>, (meshes, mesh_instances, indirect_parameters_buffer, pipeline_cache, mesh_allocator, preprocess_pipelines, preprocessing_support): SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_pbr::render::mesh::MESH_PIPELINE_VIEW_LAYOUT_SAFE_MAX_TEXTURES

*Constant*: `usize`

How many textures are allowed in the view bind group layout (`@group(0)`) before
broader compatibility with WebGL and WebGPU is at risk, due to the minimum guaranteed
values for `MAX_TEXTURE_IMAGE_UNITS` (in WebGL) and `maxSampledTexturesPerShaderStage` (in WebGPU),
currently both at 16.

We use 10 here because it still leaves us, in a worst case scenario, with 6 textures for the other bind groups.

See: <https://gpuweb.github.io/gpuweb/#limits>



## bevy_pbr::render::mesh::MeshBatchSetCompareData

*Struct*

Data that must be identical for meshes to be multi-drawn together.

**Traits:** Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::render::mesh::MeshBindGroupPair

*Struct*



## bevy_pbr::render::mesh::MeshBindGroups

*Enum*

All bind groups for meshes currently loaded.

**Variants:**
- `CpuPreprocessing(MeshPhaseBindGroups)` - The bind groups for the meshes for the entire scene, if GPU mesh
- `GpuPreprocessing(bevy_utils::TypeIdHashMap<MeshPhaseBindGroups>)` - A mapping from the type ID of a phase (e.g. [`Opaque3d`]) to the mesh

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn map_entities<M>(this: & mut Self, mapper: & mut M)`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::render::mesh::MeshCullingData

*Struct*

Information about each mesh instance needed to cull it on GPU.

This consists of its axis-aligned bounding box (AABB).

**Fields:**
- `aabb_center: bevy_math::Vec4` - The 3D center of the AABB in model space, padded with an extra unused
- `aabb_half_extents: bevy_math::Vec4` - The 3D extents of the AABB in model space, divided by two, padded with

**Traits:** Pod, ShaderSize, Zeroable, Copy

**Trait Implementations:**

- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut bevy_render::render_resource::encase::private::Writer<B>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut bevy_render::render_resource::encase::private::Reader<B>)`
- **AtomicPod**
  - `fn read_from_blob(blob: &<Self as >::Blob) -> Self`
  - `fn write_to_blob(self: &Self, blob: &<Self as >::Blob)`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut bevy_render::render_resource::encase::private::Reader<B>) -> Self`



## bevy_pbr::render::mesh::MeshCullingDataBlob

*Struct*

**Tuple Struct**: `([::core::sync::atomic::AtomicU32; 8])`

**Traits:** AtomicPodBlob

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **From**
  - `fn from(pod: &'a MeshCullingData) -> Self`
- **Default**
  - `fn default() -> Self`



## bevy_pbr::render::mesh::MeshCullingDataBuffer

*Struct*

A GPU buffer that holds the information needed to cull meshes on GPU.

At the moment, this simply holds each mesh's AABB.

To avoid wasting CPU time in the CPU culling case, this buffer will be empty
if GPU culling isn't in use.

**Tuple Struct**: `()`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_pbr::render::mesh::MeshExtractionSystems

*Struct*

A [`SystemSet`] that encompasses both [`extract_meshes_for_cpu_building`]
and [`extract_meshes_for_gpu_building`].

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`



## bevy_pbr::render::mesh::MeshFlags

*Struct*

Various flags and tightly-packed values on a mesh.

Flags grow from the top bit down; other values grow from the bottom bit
up.

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<MeshFlags>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<MeshFlags>` - Yield a set of contained named flags values.

**Traits:** PublicFlags

**Trait Implementations:**

- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: MeshFlags) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> MeshFlags`
  - `fn all_named() -> MeshFlags`



## bevy_pbr::render::mesh::MeshInputUniform

*Struct*

Information that has to be transferred from CPU to GPU in order to produce
the full [`MeshUniform`].

This is essentially a subset of the fields in [`MeshUniform`] above.

**Fields:**
- `world_from_local: [bevy_math::Vec4; 3]` - Affine 4x3 matrix transposed to 3x4.
- `lightmap_uv_rect: bevy_math::UVec2` - Four 16-bit unsigned normalized UV values packed into a `UVec2`:
- `flags: u32` - Various [`MeshFlags`].
- `previous_input_index: u32` - The index of this mesh's [`MeshInputUniform`] in the previous frame's
- `first_vertex_index: u32` - The index of this mesh's first vertex in the vertex buffer.
- `first_index_index: u32` - The index of this mesh's first index in the index buffer, if any.
- `index_count: u32` - For an indexed mesh, the number of indices that make it up; for a
- `current_skin_index: u32` - The current skin index, or `u32::MAX` if there's no skin.
- `material_and_lightmap_bind_group_slot: u32` - The material and lightmap indices, packed into 32 bits.
- `timestamp: u32` - The number of the frame on which this [`MeshInputUniform`] was built.
- `tag: u32` - User supplied tag to identify this mesh instance.
- `morph_descriptor_index: u32` - The index of the morph descriptor for this mesh instance in the
- `metadata_index: u32`
- `pad1: u32`
- `pad2: u32`
- `pad3: u32`

**Traits:** Zeroable, Copy, Pod, ShaderSize, BufferDataInput

**Trait Implementations:**

- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut bevy_render::render_resource::encase::private::Reader<B>) -> Self`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut bevy_render::render_resource::encase::private::Writer<B>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **AtomicPod**
  - `fn read_from_blob(blob: &<Self as >::Blob) -> Self`
  - `fn write_to_blob(self: &Self, blob: &<Self as >::Blob)`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut bevy_render::render_resource::encase::private::Reader<B>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_pbr::render::mesh::MeshInputUniformBlob

*Struct*

**Tuple Struct**: `([::core::sync::atomic::AtomicU32; 28])`

**Traits:** AtomicPodBlob

**Trait Implementations:**

- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **From**
  - `fn from(pod: &'a MeshInputUniform) -> Self`



## bevy_pbr::render::mesh::MeshMorphBindGroupKey

*Enum*

Data related to morph targets that we need in order to look up the bind
group for a mesh.

**Variants:**
- `NoMorphTargets` - The mesh has no morph targets.
- `Uniform(bevy_asset::AssetId<bevy_mesh::Mesh>)` - The mesh has morph targets, and the current platform doesn't support
- `Storage((bevy_render::mesh::allocator::MeshSlabId, bevy_render::mesh::allocator::MeshSlabId))` - The mesh has morph targets, and the current platform does support

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::render::mesh::MeshMorphTargetBindGroups

*Enum*

Stores bind groups for each mesh with morph targets.

If storage buffers aren't available on this platform, we use a single bind
group per mesh. If they are available, however, we use a single bind group
per metadata slab ID and per morph target slab ID (managed by the mesh allocator).

**Variants:**
- `Uniform(bevy_platform::collections::HashMap<bevy_asset::AssetId<bevy_mesh::Mesh>, MeshBindGroupPair>)` - Maps a mesh asset ID to the bind group for that mesh.
- `Storage(bevy_platform::collections::HashMap<(bevy_render::mesh::allocator::MeshSlabId, bevy_render::mesh::allocator::MeshSlabId), MeshMorphTargetStorageBindGroups>)` - Maps a metadata slab ID + morph target slab ID pair that the mesh allocator manages to the bind



## bevy_pbr::render::mesh::MeshMorphTargetStorageBindGroups

*Struct*

The bind groups associated with a single morph displacements slab.

Because a single morph displacement slab might contain morph displacements
for both meshes with skins and meshes without skins, we need two separate
bind groups here.



## bevy_pbr::render::mesh::MeshPhaseBindGroups

*Struct*

The bind groups for meshes currently loaded.

If GPU mesh preprocessing isn't in use, these are global to the scene. If
GPU mesh preprocessing is in use, these are specific to a single phase.

**Methods:**

- `fn new(render_device: &RenderDevice) -> MeshPhaseBindGroups` - Creates a new, blank, set of bind groups for this phase.
- `fn reset(self: & mut Self)`
- `fn get(self: &Self, metadata_slab_id: MeshSlabId, lightmap: Option<LightmapSlabIndex>, is_skinned: bool, morph: MeshMorphBindGroupKey, motion_vectors: bool) -> Option<&BindGroup>` - Get the appropriate `BindGroup` for `RenderMesh` with the given keys.



## bevy_pbr::render::mesh::MeshPipeline

*Struct*

All data needed to construct a pipeline for rendering 3D meshes.

**Fields:**
- `view_layouts: MeshPipelineViewLayouts` - A reference to all the mesh pipeline view layouts.
- `clustered_forward_buffer_binding_type: BufferBindingType`
- `mesh_layouts: MeshLayouts`
- `shader: bevy_asset::Handle<bevy_shader::Shader>` - The shader asset handle.
- `per_object_buffer_batch_size: Option<u32>` - `MeshUniform`s are stored in arrays in buffers. If storage buffers are available, they
- `binding_arrays_are_usable: bool` - Whether binding arrays (a.k.a. bindless textures) are usable on the
- `clustered_decals_are_usable: bool` - Whether clustered decals are usable on the current render device.
- `skins_use_uniform_buffers: bool` - Whether skins will use uniform buffers on account of storage buffers
- `metadata_use_uniform_buffers: bool` - Whether mesh metadata will use uniform buffers on account of storage buffers

**Methods:**

- `fn get_view_layout(self: &Self, layout_key: MeshPipelineViewLayoutKey) -> MeshPipelineViewLayout`

**Traits:** Resource

**Trait Implementations:**

- **GetBatchData**
  - `fn get_batch_data((mesh_instances, lightmaps, mesh_allocator, skin_uniforms, morph_indices): &SystemParamItem<<Self as >::Param>, (_entity, main_entity): (Entity, MainEntity)) -> Option<(<Self as >::BufferData, Option<(<Self as >::BatchSetCompareData, <Self as >::BatchCompareData)>)>`
- **SpecializedMeshPipeline**
  - `fn specialize(self: &Self, key: <Self as >::Key, layout: &MeshVertexBufferLayoutRef) -> Result<RenderPipelineDescriptor, SpecializedMeshPipelineError>`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **GetFullBatchData**
  - `fn get_index_and_compare_data((mesh_instances, lightmaps, mesh_allocator, _, _): &SystemParamItem<<Self as >::Param>, main_entity: MainEntity) -> Option<(NonMaxU32, Option<(<Self as >::BatchSetCompareData, <Self as >::BatchCompareData)>)>`
  - `fn get_binned_batch_data((mesh_instances, lightmaps, mesh_allocator, skin_uniforms, morph_indices): &SystemParamItem<<Self as >::Param>, main_entity: MainEntity) -> Option<<Self as >::BufferData>`
  - `fn get_binned_index((mesh_instances, _, _, _, _): &SystemParamItem<<Self as >::Param>, main_entity: MainEntity) -> Option<NonMaxU32>`
  - `fn write_batch_indirect_parameters_metadata(indexed: bool, base_output_index: u32, batch_set_index: Option<NonMaxU32>, phase_indirect_parameters_buffers: & mut UntypedPhaseIndirectParametersBuffers, indirect_parameters_offset: u32)`



## bevy_pbr::render::mesh::MeshPipelineKey

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn from_msaa_samples(msaa_samples: u32) -> Self`
- `fn from_target_format(format: TextureFormat) -> Self` - Create a pipeline key from the view's color target format.
- `fn target_format(self: &Self) -> TextureFormat` - Color target format of the main pass for this pipeline key.
- `fn msaa_samples(self: &Self) -> u32`
- `fn from_primitive_topology_and_strip_index(primitive_topology: PrimitiveTopology, strip_index_format: Option<IndexFormat>) -> Self` - Create a [`BaseMeshPipelineKey`] from mesh primitive topology and index format.
- `fn primitive_topology(self: &Self) -> PrimitiveTopology`
- `fn strip_index_format(self: &Self) -> Option<IndexFormat>`
- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u64` - Get the underlying bits value.
- `fn from_bits(bits: u64) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u64) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u64) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<MeshPipelineKey>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<MeshPipelineKey>` - Yield a set of contained named flags values.

**Traits:** Copy, Eq, PublicFlags

**Trait Implementations:**

- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Default**
  - `fn default() -> Self`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Flags**
  - `fn bits(self: &Self) -> u64`
  - `fn from_bits_retain(bits: u64) -> MeshPipelineKey`
  - `fn all_named() -> MeshPipelineKey`
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: MeshPipelineKey) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **From**
  - `fn from(value: u64) -> Self`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.



## bevy_pbr::render::mesh::MeshPipelineSystems

*Struct*

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`



## bevy_pbr::render::mesh::MeshRenderPlugin

*Struct*

Provides support for rendering 3D meshes.

**Fields:**
- `use_gpu_instance_buffer_builder: bool` - Whether we're building [`MeshUniform`]s on GPU.
- `debug_flags: bevy_render::RenderDebugFlags` - Debugging flags that can optionally be set when constructing the renderer.

**Methods:**

- `fn new(debug_flags: RenderDebugFlags) -> MeshRenderPlugin` - Creates a new [`MeshRenderPlugin`] with the given debug flags.

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
  - `fn finish(self: &Self, app: & mut App)`



## bevy_pbr::render::mesh::MeshTransforms

*Struct*

**Fields:**
- `world_from_local: bevy_math::Affine3`
- `previous_world_from_local: bevy_math::Affine3`
- `flags: u32`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::render::mesh::MeshUniform

*Struct*

**Fields:**
- `world_from_local: [bevy_math::Vec4; 3]`
- `previous_world_from_local: [bevy_math::Vec4; 3]`
- `local_from_world_transpose_a: [bevy_math::Vec4; 2]`
- `local_from_world_transpose_b: f32`
- `flags: u32`
- `lightmap_uv_rect: bevy_math::UVec2`
- `first_vertex_index: u32` - The index of this mesh's first vertex in the vertex buffer.
- `current_skin_index: u32` - The current skin index, or `u32::MAX` if there's no skin.
- `material_and_lightmap_bind_group_slot: u32` - The material and lightmap indices, packed into 32 bits.
- `tag: u32` - User supplied tag to identify this mesh instance.
- `morph_descriptor_index: u32` - The index of the morph descriptor for this mesh instance in the
- `metadata_index: u32` - The index of the mesh metadata buffer.

**Methods:**

- `fn new(mesh_transforms: &MeshTransforms, first_vertex_index: u32, material_bind_group_slot: MaterialBindGroupSlot, maybe_lightmap: Option<(LightmapSlotIndex, Rect)>, current_skin_index: Option<u32>, morph_descriptor_index: Option<MorphDescriptorIndex>, tag: Option<u32>, metadata_index: Option<u32>) -> Self`

**Traits:** ShaderSize

**Trait Implementations:**

- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut bevy_render::render_resource::encase::private::Reader<B>)`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut bevy_render::render_resource::encase::private::Reader<B>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut bevy_render::render_resource::encase::private::Writer<B>)`



## bevy_pbr::render::mesh::MeshesToReextractNextFrame

*Struct*

Holds a list of meshes that couldn't be extracted this frame because their
materials weren't prepared yet.

On subsequent frames, we try to reextract those meshes.

**Tuple Struct**: `()`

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
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_pbr::render::mesh::PreviousMeshInputUniform

*Struct*

Per-mesh-instance data that we retain from the previous frame.

**Fields:**
- `world_from_local: [bevy_math::Vec4; 3]` - The model transform, an affine 4×3 matrix transposed to 3×4.

**Traits:** Pod, ShaderSize, Zeroable, Copy

**Trait Implementations:**

- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut bevy_render::render_resource::encase::private::Writer<B>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut bevy_render::render_resource::encase::private::Reader<B>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut bevy_render::render_resource::encase::private::Reader<B>) -> Self`
- **AtomicPod**
  - `fn read_from_blob(blob: &<Self as >::Blob) -> Self`
  - `fn write_to_blob(self: &Self, blob: &<Self as >::Blob)`



## bevy_pbr::render::mesh::PreviousMeshInputUniformBlob

*Struct*

**Tuple Struct**: `([::core::sync::atomic::AtomicU32; 12])`

**Traits:** AtomicPodBlob

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **From**
  - `fn from(pod: &'a PreviousMeshInputUniform) -> Self`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Default**
  - `fn default() -> Self`



## bevy_pbr::render::mesh::RenderGpuCulledEntities

*Struct*

A resource, part of the render world, that stores all entities that are
potentially-visible and have [`NoCpuCulling`] components.

Even though this resource exists, individual views still have their own
lists of all GPU-culled entities, because render layers can alter the set of
entities visible to each view.

**Fields:**
- `entities: bevy_render::sync_world::MainEntityHashMap<bevy_camera::RenderLayers>` - A mapping from each potentially-visible entity to the render layers it's
- `added: Vec<bevy_render::sync_world::MainEntity>` - A list of all entities with GPU culling (and no CPU culling) that became
- `removed: Vec<bevy_render::sync_world::MainEntity>` - A list of all entities with GPU culling that were either despawned or
- `changed_layers: Vec<bevy_render::sync_world::MainEntity>` - A list of all entities with GPU culling that changed the set of render

**Methods:**

- `fn prepare_for_new_frame(self: & mut Self)` - Clears out the sets of newly-added entities, newly-removed entities, and
- `fn update(self: & mut Self, new_entity: MainEntity, render_layers: RenderLayers, no_cpu_culling: bool)` - Records that an entity became newly-visible or changed its set of layers
- `fn remove(self: & mut Self, old_entity: MainEntity)` - Records that an entity became newly-invisible this frame.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_pbr::render::mesh::RenderMeshInstanceCpu

*Struct*

CPU data that the render world keeps for each entity, when *not* using GPU
mesh uniform building.

**Fields:**
- `shared: RenderMeshInstanceSharedFlatBlob` - Data shared between both the CPU mesh uniform building and the GPU mesh
- `transforms: MeshTransforms` - The transform of the mesh.
- `render_layers: Option<bevy_camera::RenderLayers>` - The set of render layers that this mesh belongs to.

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_pbr::render::mesh::RenderMeshInstanceFlags

*Struct*

Various useful flags for [`RenderMeshInstance`]s.

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<RenderMeshInstanceFlags>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<RenderMeshInstanceFlags>` - Yield a set of contained named flags values.

**Traits:** Copy, Pod, PublicFlags, Zeroable

**Trait Implementations:**

- **BitOr**
  - `fn bitor(self: Self, other: RenderMeshInstanceFlags) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> RenderMeshInstanceFlags`
  - `fn all_named() -> RenderMeshInstanceFlags`
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`



## bevy_pbr::render::mesh::RenderMeshInstanceGpu

*Struct*

CPU data that the render world needs to keep for each entity that contains a
mesh when using GPU mesh uniform building.

**Fields:**
- `shared: RenderMeshInstanceSharedFlatBlob` - Thread-safe shared between both the CPU mesh uniform building and the
- `gpu_specific: RenderMeshInstanceGpuFlatBlob` - Thread-safe per-mesh-instance data that's specific to the GPU mesh
- `render_layers: Option<bevy_camera::RenderLayers>` - The render layers that this mesh instance belongs to.

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_pbr::render::mesh::RenderMeshInstanceGpuBuilder

*Struct*

Information that is gathered during the parallel portion of mesh extraction
when GPU mesh uniform building is enabled.

From this, the [`MeshInputUniform`] and [`RenderMeshInstanceGpu`] are
prepared.

**Fields:**
- `shared: RenderMeshInstanceSharedFlat` - Data that will be placed on the [`RenderMeshInstanceGpu`].
- `world_from_local: bevy_math::Affine3` - The current transform.
- `lightmap_uv_rect: bevy_math::UVec2` - Four 16-bit unsigned normalized UV values packed into a [`UVec2`]:
- `previous_input_index: Option<nonmax::NonMaxU32>` - The index of the previous mesh input.
- `render_layers: Option<bevy_camera::RenderLayers>` - The render layers that this mesh instance belongs to.
- `mesh_flags: MeshFlags` - Various flags.



## bevy_pbr::render::mesh::RenderMeshInstanceGpuFlat

*Struct*

Data in [`RenderMeshInstanceGpu`] that's both specific to the GPU
preprocessing path and POD.

This includes all the data except the `render_layers` list, which isn't POD.

**Traits:** Copy, Pod, Zeroable

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **AtomicPod**
  - `fn read_from_blob(blob: &<Self as >::Blob) -> Self`
  - `fn write_to_blob(self: &Self, blob: &<Self as >::Blob)`



## bevy_pbr::render::mesh::RenderMeshInstanceGpuFlatBlob

*Struct*

**Tuple Struct**: `([::core::sync::atomic::AtomicU32; 1])`

**Methods:**

- `fn current_uniform_index(self: &Self) -> u32`
- `fn set_current_uniform_index(self: &Self, value: u32)`

**Traits:** AtomicPodBlob

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Default**
  - `fn default() -> Self`
- **From**
  - `fn from(pod: &'a RenderMeshInstanceGpuFlat) -> Self`



## bevy_pbr::render::mesh::RenderMeshInstanceGpuPrepared

*Struct*

Data needed to construct the [`RenderMeshInstanceGpu`] for a mesh instance.



## bevy_pbr::render::mesh::RenderMeshInstanceGpuQueue

*Enum*

The per-thread queues used during [`extract_meshes_for_gpu_building`].

There are two varieties of these: one for when culling happens on CPU and
one for when culling happens on GPU. Having the two varieties avoids wasting
space if GPU culling is disabled.

**Variants:**
- `None` - The default value.
- `CpuCulling{ changed: Vec<(bevy_render::sync_world::MainEntity, RenderMeshInstanceGpuBuilder)>, removed: Vec<bevy_render::sync_world::MainEntity> }` - The version of [`RenderMeshInstanceGpuQueue`] that omits the
- `GpuCulling{ changed_cpu_culling: Vec<(bevy_render::sync_world::MainEntity, RenderMeshInstanceGpuBuilder, MeshCullingData)>, changed_gpu_culling: Vec<(bevy_render::sync_world::MainEntity, RenderMeshInstanceGpuBuilder, MeshCullingData)>, removed: Vec<bevy_render::sync_world::MainEntity> }` - The version of [`RenderMeshInstanceGpuQueue`] that contains the

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_pbr::render::mesh::RenderMeshInstanceGpuQueues

*Struct*

The per-thread queues containing mesh instances, populated during the
extract phase.

These are filled in [`extract_meshes_for_gpu_building`] and consumed in
[`collect_meshes_for_gpu_building`].

**Tuple Struct**: `()`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_pbr::render::mesh::RenderMeshInstanceShared

*Struct*

CPU data that the render world needs to keep about each entity that contains
a mesh.

**Fields:**
- `mesh_asset_id: bevy_asset::AssetId<bevy_mesh::Mesh>` - The [`AssetId`] of the mesh.
- `material_bindings_index: bevy_render::material_bind_groups::MaterialBindingId` - A slot for the material bind group index.
- `lightmap_slab_index: Option<LightmapSlabIndex>` - Index of the slab that the lightmap resides in, if a lightmap is
- `center: bevy_math::Vec3` - A representative position of the mesh instance in local space,
- `tag: u32` - User supplied tag to identify this mesh instance.
- `flags: RenderMeshInstanceFlags` - Various flags.



## bevy_pbr::render::mesh::RenderMeshInstanceSharedFlat

*Struct*

The thread-safe POD that's stored for each mesh, common to both the CPU and
GPU preprocessing paths.

Fields here are formatted in such a way as to implement [`bytemuck::Pod`]:
i.e. with no vectors and no enums. A corresponding
[`RenderMeshInstanceSharedFlatBlob`] is provided, for in-place update in
shared memory.

**Traits:** Zeroable, Copy, Pod

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **AtomicPod**
  - `fn read_from_blob(blob: &<Self as >::Blob) -> Self`
  - `fn write_to_blob(self: &Self, blob: &<Self as >::Blob)`



## bevy_pbr::render::mesh::RenderMeshInstanceSharedFlatBlob

*Struct*

**Tuple Struct**: `([::core::sync::atomic::AtomicU32; 11])`

**Methods:**

- `fn mesh_asset_id_flat(self: &Self) -> MeshAssetIdFlat`
- `fn set_mesh_asset_id_flat(self: &Self, value: MeshAssetIdFlat)`
- `fn material_bindings_index(self: &Self) -> MaterialBindingId`
- `fn set_material_bindings_index(self: &Self, value: MaterialBindingId)`
- `fn lightmap_slab_index_flat(self: &Self) -> LightmapSlabIndexFlat`
- `fn set_lightmap_slab_index_flat(self: &Self, value: LightmapSlabIndexFlat)`
- `fn tag(self: &Self) -> u32`
- `fn set_tag(self: &Self, value: u32)`
- `fn flags(self: &Self) -> RenderMeshInstanceFlags`
- `fn set_flags(self: &Self, value: RenderMeshInstanceFlags)`
- `fn mesh_asset_id(self: &Self) -> AssetId<Mesh>`
- `fn set_mesh_asset_id(self: &Self, asset_id: AssetId<Mesh>)`
- `fn lightmap_slab_index(self: &Self) -> Option<LightmapSlabIndex>`
- `fn set_lightmap_slab_index(self: &Self, lightmap_slab_index: Option<LightmapSlabIndex>)`
- `fn should_batch(self: &Self) -> bool` - Returns true if this entity is eligible to participate in automatic

**Traits:** AtomicPodBlob

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **From**
  - `fn from(pod: &'a RenderMeshInstanceSharedFlat) -> Self`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Default**
  - `fn default() -> Self`



## bevy_pbr::render::mesh::RenderMeshInstances

*Enum*

Information that the render world keeps about each entity that contains a
mesh.

The set of information needed is different depending on whether CPU or GPU
[`MeshUniform`] building is in use.

**Variants:**
- `CpuBuilding(RenderMeshInstancesCpu)` - Information needed when using CPU mesh instance data building.
- `GpuBuilding(RenderMeshInstancesGpu)` - Information needed when using GPU mesh instance data building.

**Methods:**

- `fn mesh_asset_id(self: &Self, entity: MainEntity) -> Option<AssetId<Mesh>>` - Returns the ID of the mesh asset attached to the given entity, if any.
- `fn render_mesh_queue_data(self: &Self, entity: MainEntity) -> Option<RenderMeshQueueData>` - Constructs [`RenderMeshQueueData`] for the given entity, if it has a

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn map_entities<M>(this: & mut Self, mapper: & mut M)`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::render::mesh::RenderMeshInstancesCpu

*Struct*

Information that the render world keeps about each entity that contains a
mesh, when using CPU mesh instance data building.

**Tuple Struct**: `()`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_pbr::render::mesh::RenderMeshInstancesGpu

*Struct*

Information that the render world keeps about each entity that contains a
mesh, when using GPU mesh instance data building.

**Tuple Struct**: `()`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_pbr::render::mesh::RenderMeshQueueData

*Struct*

Data that [`crate::material::queue_material_meshes`] and similar systems
need in order to place entities that contain meshes in the right batch.

**Generic Parameters:**
- 'a

**Fields:**
- `shared: &'a RenderMeshInstanceSharedFlatBlob` - General information about the mesh instance.
- `render_layers: Option<bevy_camera::RenderLayers>` - The render layers that this mesh instance belongs to.
- `current_uniform_index: bevy_render::InputUniformIndex` - The index of the [`MeshInputUniform`] in the GPU buffer for this mesh

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_pbr::render::mesh::SetMeshBindGroup

*Struct*

**Generic Parameters:**
- const I

**Unit Struct**

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(item: &P, has_motion_vector_prepass: bool, _item_query: Option<()>, (render_device, bind_groups, mesh_instances, skin_uniforms, morph_indices, mesh_allocator, lightmaps, metadata_fallback_buffer): SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_pbr::render::mesh::SetMeshViewBindGroup

*Struct*

**Generic Parameters:**
- const I

**Unit Struct**

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(_item: &P, (mesh_view_bind_group): ROQueryItem<'w, <Self as >::ViewQuery>, _entity: Option<()>, _: SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_pbr::render::mesh::SetMeshViewBindingArrayBindGroup

*Struct*

**Generic Parameters:**
- const I

**Unit Struct**

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(_item: &P, (mesh_view_bind_group): ROQueryItem<'w, <Self as >::ViewQuery>, _entity: Option<()>, _: SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_pbr::render::mesh::SetMeshViewEmptyBindGroup

*Struct*

**Generic Parameters:**
- const I

**Unit Struct**

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(_item: &P, (mesh_view_bind_group): ROQueryItem<'w, <Self as >::ViewQuery>, _entity: Option<()>, _: SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_pbr::render::mesh::ViewKeyCache

*Struct*

This resource caches [`MeshPipelineKey`]s for each view with pre-enabled features needed to properly
setup the [`MeshViewBindGroup`] layout in specialized [`MeshPipeline`]s.

**Tuple Struct**: `()`

**Traits:** Resource

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## bevy_pbr::render::mesh::build_dummy_white_gpu_image

*Function*

A 1x1x1 'all 1.0' texture to use as a dummy texture in place of optional [`crate::pbr_material::StandardMaterial`] textures

```rust
fn build_dummy_white_gpu_image(render_device: Res<bevy_render::RenderDevice>, default_sampler: Res<bevy_render::DefaultImageSampler>, render_queue: Res<bevy_render::RenderQueue>) -> bevy_render::GpuImage
```



## bevy_pbr::render::mesh::check_views_need_specialization

*Function*

```rust
fn check_views_need_specialization(view_key_cache: ResMut<ViewKeyCache>, dirty_specializations: ResMut<bevy_render::camera::DirtySpecializations>, views: Query<(&bevy_render::view::ExtractedView, Option<&bevy_render::camera::ExtractedCamera>, &bevy_render::prelude::Msaa, (Option<&bevy_core_pipeline::tonemapping::Tonemapping>, Option<&bevy_core_pipeline::tonemapping::DebandDither>), Option<&bevy_light::ShadowFilteringMethod>, Has<ScreenSpaceAmbientOcclusion>, (Has<bevy_core_pipeline::prepass::NormalPrepass>, Has<bevy_core_pipeline::prepass::DepthPrepass>, Has<bevy_core_pipeline::prepass::MotionVectorPrepass>, Has<bevy_core_pipeline::prepass::DeferredPrepass>), Option<&ScreenSpaceTransmission>, Has<bevy_render::camera::TemporalJitter>, Option<&bevy_camera::Projection>, Has<DistanceFog>, (Has<RenderViewLightProbes<bevy_light::EnvironmentMapLight>>, Has<RenderViewLightProbes<bevy_light::IrradianceVolume>>), (Has<bevy_core_pipeline::oit::OrderIndependentTransparencySettings>, Has<ExtractedAtmosphere>, Has<ScreenSpaceReflectionsUniform>, Has<crate::contact_shadows::ContactShadows>))>, seen_views: Local<bevy_platform::collections::HashSet<bevy_render::RetainedViewEntity>>)
```



## bevy_pbr::render::mesh::collect_gpu_culled_meshes

*Function*

Transfers entities from [`RenderGpuCulledEntities`] to the
[`RenderVisibleEntities`] and [`RenderShadowMapVisibleEntities`] components
on each view.

Each view must maintain a separate list of GPU-culled entities because the
views and entities might belong to different render layers.

```rust
fn collect_gpu_culled_meshes(cameras: Query<(Option<&bevy_camera::RenderLayers>, & mut bevy_render::view::RenderVisibleEntities), With<bevy_render::view::ExtractedView>>, lights: Query<(Option<&bevy_camera::RenderLayers>, & mut bevy_render::view::RenderShadowMapVisibleEntities)>, render_gpu_culled_entities: Res<RenderGpuCulledEntities>)
```



## bevy_pbr::render::mesh::collect_meshes_for_gpu_building

*Function*

Creates the [`RenderMeshInstanceGpu`]s and [`MeshInputUniform`]s when GPU
preprocessing is in use.

```rust
fn collect_meshes_for_gpu_building(render_mesh_instances: ResMut<RenderMeshInstances>, batched_instance_buffers: ResMut<gpu_preprocessing::BatchedInstanceBuffers<MeshUniform, MeshInputUniform>>, mesh_culling_data_buffer: ResMut<MeshCullingDataBuffer>, render_mesh_instance_queues: ResMut<RenderMeshInstanceGpuQueues>, render_gpu_culled_entities: ResMut<RenderGpuCulledEntities>, mesh_allocator: Res<bevy_render::allocator::MeshAllocator>, mesh_material_ids: Res<RenderMaterialInstances>, render_material_bindings: Res<bevy_render::material_bind_groups::RenderMaterialBindings>, render_lightmaps: Res<RenderLightmaps>, skin_uniforms: Res<SkinUniforms>, morph_indices: Res<crate::MorphIndices>, frame_count: Res<bevy_diagnostic::FrameCount>, meshes_to_reextract_next_frame: ResMut<MeshesToReextractNextFrame>)
```



## bevy_pbr::render::mesh::extract_meshes_for_cpu_building

*Function*

Extracts meshes from the main world into the render world, populating the
[`RenderMeshInstances`].

This is the variant of the system that runs when we're *not* using GPU
[`MeshUniform`] building.

```rust
fn extract_meshes_for_cpu_building(render_mesh_instances: ResMut<RenderMeshInstances>, mesh_material_ids: Res<RenderMaterialInstances>, render_material_bindings: Res<bevy_render::material_bind_groups::RenderMaterialBindings>, render_visibility_ranges: Res<bevy_render::RenderVisibilityRanges>, render_mesh_instance_queues: Local<bevy_utils::Parallel<Vec<(Entity, RenderMeshInstanceCpu)>>>, meshes_query: bevy_render::Extract<Query<(Entity, &bevy_camera::ViewVisibility, &bevy_transform::components::GlobalTransform, Option<&PreviousGlobalTransform>, &bevy_mesh::Mesh3d, Option<&bevy_mesh::MeshTag>, Has<bevy_camera::NoFrustumCulling>, Has<bevy_light::NotShadowReceiver>, Has<bevy_light::TransmittedShadowReceiver>, Has<bevy_light::NotShadowCaster>, Has<bevy_render::NoAutomaticBatching>, Option<&bevy_camera::VisibilityRange>, Option<&bevy_camera::RenderLayers>)>>)
```



## bevy_pbr::render::mesh::extract_meshes_for_gpu_building

*Function*

Extracts meshes from the main world to thread-local buffers in the render
world.

This is optimized to only look at entities that have changed since the last
frame.

This is the variant of the system that runs when we're using GPU
[`MeshUniform`] building.

```rust
fn extract_meshes_for_gpu_building(render_mesh_instances: ResMut<RenderMeshInstances>, render_visibility_ranges: Res<bevy_render::RenderVisibilityRanges>, render_mesh_instance_queues: ResMut<RenderMeshInstanceGpuQueues>, changed_meshes_query: bevy_render::Extract<Query<(Entity, Read<bevy_camera::ViewVisibility>, Read<bevy_transform::components::GlobalTransform>, Option<Read<PreviousGlobalTransform>>, Option<Read<Lightmap>>, Option<Read<bevy_camera::primitives::Aabb>>, Read<bevy_mesh::Mesh3d>, Option<Read<bevy_mesh::MeshTag>>, (Has<bevy_camera::NoFrustumCulling>, Has<bevy_light::NotShadowReceiver>, Has<bevy_light::TransmittedShadowReceiver>, Has<bevy_light::NotShadowCaster>, Has<bevy_render::NoAutomaticBatching>, Has<bevy_camera::visibility::NoCpuCulling>), Option<Read<bevy_camera::VisibilityRange>>, Option<Read<bevy_camera::RenderLayers>>), Or<(Changed<bevy_camera::ViewVisibility>, Changed<bevy_transform::components::GlobalTransform>, Changed<PreviousGlobalTransform>, Changed<Lightmap>, Changed<bevy_camera::primitives::Aabb>, Changed<bevy_mesh::Mesh3d>, Changed<bevy_mesh::MeshTag>, Or<(Changed<bevy_camera::NoFrustumCulling>, Changed<bevy_light::NotShadowReceiver>, Changed<bevy_light::TransmittedShadowReceiver>, Changed<bevy_light::NotShadowCaster>, Changed<bevy_render::NoAutomaticBatching>, Changed<bevy_camera::visibility::NoCpuCulling>)>, Changed<bevy_camera::VisibilityRange>, Changed<bevy_mesh::skinning::SkinnedMesh>, Changed<bevy_camera::RenderLayers>)>>>, (removed_previous_global_transform_query, removed_lightmap_query, removed_aabb_query, removed_mesh_tag_query, removed_no_frustum_culling_query, removed_not_shadow_receiver_query, removed_transmitted_receiver_query, removed_not_shadow_caster_query, removed_no_automatic_batching_query, removed_no_cpu_culling_query, removed_visibility_range_query, removed_skinned_mesh_query, removed_render_layers_query): (bevy_render::Extract<RemovedComponents<PreviousGlobalTransform>>, bevy_render::Extract<RemovedComponents<Lightmap>>, bevy_render::Extract<RemovedComponents<bevy_camera::primitives::Aabb>>, bevy_render::Extract<RemovedComponents<bevy_mesh::MeshTag>>, bevy_render::Extract<RemovedComponents<bevy_camera::NoFrustumCulling>>, bevy_render::Extract<RemovedComponents<bevy_light::NotShadowReceiver>>, bevy_render::Extract<RemovedComponents<bevy_light::TransmittedShadowReceiver>>, bevy_render::Extract<RemovedComponents<bevy_light::NotShadowCaster>>, bevy_render::Extract<RemovedComponents<bevy_render::NoAutomaticBatching>>, bevy_render::Extract<RemovedComponents<bevy_camera::visibility::NoCpuCulling>>, bevy_render::Extract<RemovedComponents<bevy_camera::VisibilityRange>>, bevy_render::Extract<RemovedComponents<bevy_mesh::skinning::SkinnedMesh>>, bevy_render::Extract<RemovedComponents<bevy_camera::RenderLayers>>), all_meshes_query: bevy_render::Extract<Query<(Entity, Read<bevy_camera::ViewVisibility>, Read<bevy_transform::components::GlobalTransform>, Option<Read<PreviousGlobalTransform>>, Option<Read<Lightmap>>, Option<Read<bevy_camera::primitives::Aabb>>, Read<bevy_mesh::Mesh3d>, Option<Read<bevy_mesh::MeshTag>>, (Has<bevy_camera::NoFrustumCulling>, Has<bevy_light::NotShadowReceiver>, Has<bevy_light::TransmittedShadowReceiver>, Has<bevy_light::NotShadowCaster>, Has<bevy_render::NoAutomaticBatching>, Has<bevy_camera::visibility::NoCpuCulling>), Option<Read<bevy_camera::VisibilityRange>>, Option<Read<bevy_camera::RenderLayers>>)>>, removed_meshes_query: bevy_render::Extract<RemovedComponents<bevy_mesh::Mesh3d>>, gpu_culling_query: bevy_render::Extract<Query<(), (With<bevy_camera::Camera>, Without<bevy_render::NoIndirectDrawing>)>>, meshes_to_reextract_next_frame: ResMut<MeshesToReextractNextFrame>, reextract_entities: Local<bevy_ecs::entity::EntityHashSet>, potential_reextraction_set: Local<indexmap::IndexSet<Entity, bevy_ecs::entity::EntityHash>>, potential_reextraction_bitfield: Local<Vec<core::sync::atomic::AtomicU64>>)
```



## bevy_pbr::render::mesh::get_image_texture

*Function*

```rust
fn get_image_texture<'a>(dummy_white_gpu_image: &'a bevy_render::GpuImage, gpu_images: &'a bevy_render::render_asset::RenderAssets<bevy_render::GpuImage>, handle_option: &Option<bevy_asset::Handle<bevy_image::Image>>) -> Option<(&'a TextureView, &'a Sampler)>
```



## bevy_pbr::render::mesh::prepare_mesh_bind_groups

*Function*

Creates the per-mesh bind groups for each type of mesh and each phase.

```rust
fn prepare_mesh_bind_groups(commands: Commands, meshes: Res<bevy_render::render_asset::RenderAssets<bevy_render::RenderMesh>>, mesh_pipeline: Res<MeshPipeline>, render_device: Res<bevy_render::RenderDevice>, pipeline_cache: Res<PipelineCache>, cpu_batched_instance_buffer: Option<Res<no_gpu_preprocessing::BatchedInstanceBuffer<MeshUniform>>>, gpu_batched_instance_buffers: Option<Res<gpu_preprocessing::BatchedInstanceBuffers<MeshUniform, MeshInputUniform>>>, skins_uniform: Res<SkinUniforms>, weights_uniform: Res<crate::MorphUniforms>, mesh_allocator: Res<bevy_render::allocator::MeshAllocator>, render_morph_target_allocator: Res<bevy_render::mesh::morph::RenderMorphTargetAllocator>, render_lightmaps: Res<RenderLightmaps>, metadata_fallback_buffer: Res<bevy_render::mesh::MeshMetadataFallbackBuffer>, mesh_bind_groups: Option<ResMut<MeshBindGroups>>)
```



## bevy_pbr::render::mesh::set_mesh_motion_vector_flags

*Function*

A system that sets the [`RenderMeshInstanceFlags`] for each mesh based on
whether the previous frame had skins and/or morph targets.

Ordinarily, [`RenderMeshInstanceFlags`] are set during the extraction phase.
However, we can't do that for the flags related to skins and morph targets
because the previous frame's skin and morph targets are the responsibility
of [`extract_skins`] and [`extract_morphs`] respectively. We want to run
those systems in parallel with mesh extraction for performance, so we need
to defer setting of these mesh instance flags to after extraction, which
this system does. An alternative to having skin- and morph-target-related
data in [`RenderMeshInstanceFlags`] would be to have
[`crate::material::queue_material_meshes`] check the skin and morph target
tables for each mesh, but that would be too slow in the hot mesh queuing
loop.

```rust
fn set_mesh_motion_vector_flags(render_mesh_instances: ResMut<RenderMeshInstances>, skin_uniforms: Res<SkinUniforms>, morph_indices: Res<crate::MorphIndices>)
```



## bevy_pbr::render::mesh::setup_morph_and_skinning_defs

*Function*

```rust
fn setup_morph_and_skinning_defs(mesh_layouts: &MeshLayouts, layout: &bevy_mesh::MeshVertexBufferLayoutRef, offset: u32, key: &MeshPipelineKey, shader_defs: & mut Vec<bevy_shader::ShaderDefVal>, vertex_attributes: & mut Vec<bevy_mesh::VertexAttributeDescriptor>, skins_use_uniform_buffers: bool) -> BindGroupLayoutDescriptor
```



