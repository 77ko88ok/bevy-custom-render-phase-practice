**bevy_pbr > render > morph**

# Module: render::morph

## Contents

**Structs**

- [`GpuMorphDescriptor`](#gpumorphdescriptor) - Information that the GPU needs about a single mesh instance that uses morph
- [`MorphDescriptorIndex`](#morphdescriptorindex) - The index of the [`GpuMorphDescriptor`] in the `morph_descriptors` buffer.
- [`MorphIndex`](#morphindex)
- [`MorphUniforms`](#morphuniforms) - The GPU buffers containing morph weights for all meshes with morph targets.
- [`MorphWeightsInfo`](#morphweightsinfo) - Information that the CPU needs about each morh target for the purposes of

**Enums**

- [`MorphIndices`](#morphindices) - Maps each mesh affected by morph targets to the applicable offset within the

**Functions**

- [`extract_morphs`](#extract_morphs)
- [`no_automatic_morph_batching`](#no_automatic_morph_batching)
- [`prepare_morph_descriptors`](#prepare_morph_descriptors) - A system that writes [`GpuMorphDescriptor`] values to the [`MorphUniforms`]
- [`write_morph_buffers`](#write_morph_buffers) - A system that writes the buffers inside [`MorphUniforms`] to the GPU.

---

## bevy_pbr::render::morph::GpuMorphDescriptor

*Struct*

Information that the GPU needs about a single mesh instance that uses morph
targets.

**Fields:**
- `current_weights_offset: u32` - The index of the first morph target weight in the `morph_weights` array.
- `prev_weights_offset: u32` - The index of the first morph target weight in the `prev_morph_weights`
- `targets_offset: u32` - The index of the first morph target for this mesh in the
- `vertex_count: u32` - The number of vertices in the mesh.
- `weight_count: u32` - The number of morph targets this mesh has.

**Traits:** Zeroable, Copy, Pod, ShaderSize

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
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut bevy_render::render_resource::encase::private::Reader<B>)`



## bevy_pbr::render::morph::MorphDescriptorIndex

*Struct*

The index of the [`GpuMorphDescriptor`] in the `morph_descriptors` buffer.

**Tuple Struct**: `(u32)`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## bevy_pbr::render::morph::MorphIndex

*Struct*

**Fields:**
- `index: u32`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::render::morph::MorphIndices

*Enum*

Maps each mesh affected by morph targets to the applicable offset within the
[`MorphUniforms`] buffer.

We store both the current frame's mapping and the previous frame's mapping
for the purposes of motion vector calculation.

**Variants:**
- `Uniform{ current: bevy_render::sync_world::MainEntityHashMap<MorphIndex>, prev: bevy_render::sync_world::MainEntityHashMap<MorphIndex> }` - The variant used when storage buffers aren't supported on the current
- `Storage{ morph_weights_info: bevy_render::sync_world::MainEntityHashMap<MorphWeightsInfo>, gpu_descriptor_indices: bevy_render::sync_world::MainEntityHashMap<MorphDescriptorIndex>, gpu_descriptor_free_list: Vec<MorphDescriptorIndex> }` - The variant used when storage buffers are supported on the current

**Methods:**

- `fn morph_descriptor_index(self: &Self, main_entity: MainEntity) -> Option<MorphDescriptorIndex>` - Returns the index of the morph descriptor in the morph descriptor table

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn map_entities<M>(this: & mut Self, mapper: & mut M)`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **FromWorld**
  - `fn from_world(world: & mut World) -> MorphIndices`



## bevy_pbr::render::morph::MorphUniforms

*Struct*

The GPU buffers containing morph weights for all meshes with morph targets.

This is double-buffered: we store the weights of the previous frame in
addition to those of the current frame. This is for motion vector
calculation. Every frame, we swap buffers and reuse the morph target weight
buffer from two frames ago for the current frame.

**Fields:**
- `current_buffer: bevy_render::RawBufferVec<f32>` - The morph weights for the current frame.
- `prev_buffer: bevy_render::RawBufferVec<f32>` - The morph weights for the previous frame.
- `descriptors_buffer: Option<bevy_render::RawBufferVec<GpuMorphDescriptor>>` - Information that the GPU needs about each morph target.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **FromWorld**
  - `fn from_world(world: & mut World) -> MorphUniforms`



## bevy_pbr::render::morph::MorphWeightsInfo

*Struct*

Information that the CPU needs about each morh target for the purposes of
weight calculation.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::render::morph::extract_morphs

*Function*

```rust
fn extract_morphs(morph_indices: ResMut<MorphIndices>, uniform: ResMut<MorphUniforms>, query: bevy_render::Extract<Query<(Entity, &bevy_camera::visibility::ViewVisibility, &bevy_mesh::morph::MeshMorphWeights)>>, weights_query: bevy_render::Extract<Query<&bevy_mesh::morph::MorphWeights>>, render_device: Res<bevy_render::RenderDevice>)
```



## bevy_pbr::render::morph::no_automatic_morph_batching

*Function*

```rust
fn no_automatic_morph_batching(commands: Commands, query: Query<Entity, (With<bevy_mesh::morph::MeshMorphWeights>, Without<bevy_render::batching::NoAutomaticBatching>)>, render_device: Res<bevy_render::RenderDevice>)
```



## bevy_pbr::render::morph::prepare_morph_descriptors

*Function*

A system that writes [`GpuMorphDescriptor`] values to the [`MorphUniforms`]
for each mesh instance with morph targets.

As morph descriptors are only used when the platform supports storage
buffers, if the platform doesn't support storage buffers, this system does
nothing.

```rust
fn prepare_morph_descriptors(morph_indices: ResMut<MorphIndices>, morph_uniforms: ResMut<MorphUniforms>, render_mesh_instances: Res<crate::RenderMeshInstances>, meshes: Res<bevy_render::render_asset::RenderAssets<bevy_render::mesh::RenderMesh>>, mesh_allocator: Res<bevy_render::mesh::allocator::MeshAllocator>)
```



## bevy_pbr::render::morph::write_morph_buffers

*Function*

A system that writes the buffers inside [`MorphUniforms`] to the GPU.

```rust
fn write_morph_buffers(render_device: Res<bevy_render::RenderDevice>, render_queue: Res<bevy_render::RenderQueue>, uniform: ResMut<MorphUniforms>)
```



