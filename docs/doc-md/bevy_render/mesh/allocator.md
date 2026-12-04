**bevy_render > mesh > allocator**

# Module: mesh::allocator

## Contents

**Structs**

- [`ElementLayout`](#elementlayout) - Information about the size of individual elements within a slab.
- [`MeshAllocationKey`](#meshallocationkey) - The handle used to retrieve a single mesh allocation.
- [`MeshAllocator`](#meshallocator) - Manages the assignment of mesh data to GPU buffers.
- [`MeshAllocatorPlugin`](#meshallocatorplugin) - A plugin that manages GPU memory for mesh data.
- [`MeshAllocatorSettings`](#meshallocatorsettings) - Tunable parameters that customize the behavior of the allocator.
- [`MeshSlabItem`](#meshslabitem) - The [`SlabItem`] implementation that describes the information needed to
- [`MeshSlabs`](#meshslabs) - IDs of the slabs associated with a single mesh.

**Enums**

- [`ElementClass`](#elementclass) - The type of element that a mesh slab can store.

**Functions**

- [`allocate_and_free_meshes`](#allocate_and_free_meshes) - A system that processes newly-extracted or newly-removed meshes and writes

**Type Aliases**

- [`MeshBufferSlice`](#meshbufferslice) - The slab buffer and location within that slab in which each mesh is
- [`MeshSlabId`](#meshslabid) - The ID of a single slab.

---

## bevy_render::mesh::allocator::ElementClass

*Enum*

The type of element that a mesh slab can store.

**Variants:**
- `Metadata` - Per-mesh metadata, except for meshes without `final_aabb` and `final_uv_ranges`.
- `Vertex` - Data for a vertex.
- `Index` - A vertex index.
- `MorphTarget` - Displacement data for a morph target.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## bevy_render::mesh::allocator::ElementLayout

*Struct*

Information about the size of individual elements within a slab.

Slab objects are allocated in units of *slots*. Usually, each element takes
up one slot, and so elements and slots are equivalent. Occasionally,
however, a slot may consist of 2 or even 4 elements. This occurs when the
size of an element isn't divisible by [`COPY_BUFFER_ALIGNMENT`]. When we
resize buffers, we perform GPU-to-GPU copies to shuffle the existing
elements into their new positions, and such copies must be on
[`COPY_BUFFER_ALIGNMENT`] boundaries. Slots solve this problem by
guaranteeing that the size of an allocation quantum is divisible by both the
size of an element and [`COPY_BUFFER_ALIGNMENT`], so we can relocate it
freely.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SlabItemLayout**
  - `fn size(self: &Self) -> u64`
  - `fn elements_per_slot(self: &Self) -> u32`
  - `fn buffer_usages(self: &Self) -> BufferUsages`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## bevy_render::mesh::allocator::MeshAllocationKey

*Struct*

The handle used to retrieve a single mesh allocation.

**Fields:**
- `mesh_id: bevy_asset::AssetId<crate::Mesh>` - The ID of the mesh asset.
- `class: ElementClass` - The type of data: vertex data, index data, or morph data.

**Methods:**

- `fn new(mesh_id: AssetId<Mesh>, class: ElementClass) -> Self` - Creates a new [`MeshAllocationKey`] for the given mesh asset ID and

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_render::mesh::allocator::MeshAllocator

*Struct*

Manages the assignment of mesh data to GPU buffers.

The Bevy renderer tries to pack vertex and index data for multiple meshes
together so that multiple meshes can be drawn back-to-back without any
rebinding. This resource manages these buffers.

The [`MeshAllocatorSettings`] allows you to tune the behavior of the
allocator for better performance with your use case. Most applications won't
need to change the settings from their default values.


**Methods:**

- `fn mesh_metadata_slice(self: &Self, mesh_id: &AssetId<Mesh>) -> Option<MeshBufferSlice>` - Returns the buffer and range within that buffer of the metadata for
- `fn meshes_displaced_by_slab_growth(self: &Self) -> impl Trait` - Meshes that had the buffer under their vertex or index data replaced this frame by a slab
- `fn mesh_vertex_slice(self: &Self, mesh_id: &AssetId<Mesh>) -> Option<MeshBufferSlice>` - Returns the buffer and range within that buffer of the vertex data for
- `fn mesh_index_slice(self: &Self, mesh_id: &AssetId<Mesh>) -> Option<MeshBufferSlice>` - Returns the buffer and range within that buffer of the index data for
- `fn mesh_morph_target_slice(self: &Self, mesh_id: &AssetId<Mesh>) -> Option<MeshBufferSlice>` - Returns the buffer and range within that buffer of the morph target data
- `fn mesh_slabs(self: &Self, mesh_id: &AssetId<Mesh>) -> Option<MeshSlabs>` - Returns the IDs of the vertex buffer and index buffer respectively for
- `fn index_allocation_count(self: &Self) -> usize` - Returns the number of index allocations that this mesh allocator
- `fn morph_target_slabs(self: &Self) -> impl Trait` - Returns an iterator over all slabs that contain morph targets.
- `fn metadata_slabs(self: &Self) -> impl Trait`

**Traits:** Resource

**Trait Implementations:**

- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **FromWorld**
  - `fn from_world(world: & mut World) -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_render::mesh::allocator::MeshAllocatorPlugin

*Struct*

A plugin that manages GPU memory for mesh data.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
  - `fn finish(self: &Self, app: & mut App)`



## bevy_render::mesh::allocator::MeshAllocatorSettings

*Struct*

Tunable parameters that customize the behavior of the allocator.

Generally, these parameters adjust the tradeoff between memory fragmentation
and speed. You can adjust them as desired for your application. Most
applications can stick with the default values.

**Fields:**
- `slab_allocator_settings: crate::SlabAllocatorSettings`
- `extra_buffer_usages: wgpu::BufferUsages` - Additional buffer usages to add to any vertex or index buffers created.

**Traits:** Resource

**Trait Implementations:**

- **Default**
  - `fn default() -> MeshAllocatorSettings`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_render::mesh::allocator::MeshBufferSlice

*Type Alias*: `crate::SlabAllocationBufferSlice<'a, MeshSlabItem>`

The slab buffer and location within that slab in which each mesh is
allocated.



## bevy_render::mesh::allocator::MeshSlabId

*Type Alias*: `crate::SlabId<MeshSlabItem>`

The ID of a single slab.



## bevy_render::mesh::allocator::MeshSlabItem

*Struct*

The [`SlabItem`] implementation that describes the information needed to
allocate and free meshes.

**Unit Struct**

**Trait Implementations:**

- **SlabItem**
  - `fn label() -> Cow<'static, str>`



## bevy_render::mesh::allocator::MeshSlabs

*Struct*

IDs of the slabs associated with a single mesh.

**Fields:**
- `vertex_slab_id: MeshSlabId` - The slab storing the mesh's vertex data.
- `index_slab_id: Option<MeshSlabId>` - The slab storing the mesh's index data, if the mesh is indexed.
- `metadata_slab_id: Option<MeshSlabId>` - The slab storing the mesh's metadata.
- `morph_target_slab_id: Option<MeshSlabId>` - The slab storing the mesh's morph target displacements, if the mesh has

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_render::mesh::allocator::allocate_and_free_meshes

*Function*

A system that processes newly-extracted or newly-removed meshes and writes
their data into buffers or frees their data as appropriate.

```rust
fn allocate_and_free_meshes(mesh_allocator: bevy_ecs::ResMut<MeshAllocator>, mesh_allocator_settings: bevy_ecs::Res<MeshAllocatorSettings>, extracted_meshes: bevy_ecs::Res<crate::ExtractedAssets<crate::RenderMesh>>, mesh_vertex_buffer_layouts: bevy_ecs::ResMut<crate::MeshVertexBufferLayouts>, render_device: bevy_ecs::Res<crate::RenderDevice>, render_queue: bevy_ecs::Res<crate::RenderQueue>)
```



