**bevy_render > mesh**

# Module: mesh

## Contents

**Modules**

- [`allocator`](#allocator) - Manages mesh vertex and index buffers.
- [`morph`](#morph)

**Structs**

- [`MeshMetadata`](#meshmetadata) - Per-mesh metadata, stored in [`crate::mesh::allocator::MeshAllocator`].
- [`MeshMetadataFallbackBuffer`](#meshmetadatafallbackbuffer) - Metadata slab ID and buffer of [`MeshMetadataFallbackMesh`],
- [`MeshMetadataFallbackMesh`](#meshmetadatafallbackmesh)
- [`MeshRenderAssetPlugin`](#meshrenderassetplugin) - Makes sure that [`Mesh`]es are extracted and prepared for the GPU.
- [`RenderMesh`](#rendermesh) - The render world representation of a [`Mesh`].

**Enums**

- [`RenderMeshBufferInfo`](#rendermeshbufferinfo) - The index/vertex buffer info of a [`RenderMesh`].

**Functions**

- [`prepare_mesh_metadata_fallback_buffer`](#prepare_mesh_metadata_fallback_buffer)

---

## bevy_render::mesh::MeshMetadata

*Struct*

Per-mesh metadata, stored in [`crate::mesh::allocator::MeshAllocator`].
Currently this is used to decompress vertex.

**Fields:**
- `aabb_center: glam::Vec3`
- `pad1: u32`
- `aabb_half_extents: glam::Vec3`
- `pad2: u32`
- `uv_channels_min_and_extents: [glam::Vec4; 2]`

**Traits:** Zeroable, Copy, Pod, ShaderSize

**Trait Implementations:**

- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut encase::private::Writer<B>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut encase::private::Reader<B>)`
- **Default**
  - `fn default() -> Self`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut encase::private::Reader<B>) -> Self`



## bevy_render::mesh::MeshMetadataFallbackBuffer

*Struct*

Metadata slab ID and buffer of [`MeshMetadataFallbackMesh`],
used to fill bind group for mesh without metadata.

**Fields:**
- `slab_id: crate::MeshSlabId`
- `buffer: crate::render_resource::Buffer`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_render::mesh::MeshMetadataFallbackMesh

*Struct*

**Tuple Struct**: `(bevy_asset::Handle<Mesh>)`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_render::mesh::MeshRenderAssetPlugin

*Struct*

Makes sure that [`Mesh`]es are extracted and prepared for the GPU.
Does *not* add the [`Mesh`] as an asset. Use [`MeshPlugin`] for that.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
  - `fn finish(self: &Self, app: & mut App)`



## bevy_render::mesh::RenderMesh

*Struct*

The render world representation of a [`Mesh`].

**Fields:**
- `vertex_count: u32` - The number of vertices in the mesh.
- `aabb_center: glam::Vec3` - The 3D center of the mesh in model space.
- `buffer_info: RenderMeshBufferInfo` - Information about the mesh data buffers, including whether the mesh uses
- `key_bits: BaseMeshPipelineKey` - Precomputed pipeline key bits for this mesh.
- `layout: MeshVertexBufferLayoutRef` - A reference to the vertex buffer layout.

**Methods:**

- `fn primitive_topology(self: &Self) -> PrimitiveTopology` - Returns the primitive topology of this mesh (triangles, triangle strips,
- `fn indexed(self: &Self) -> bool` - Returns true if this mesh uses an index buffer or false otherwise.
- `fn index_format(self: &Self) -> Option<IndexFormat>`
- `fn has_morph_targets(self: &Self) -> bool`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **RenderAsset**
  - `fn asset_usage(mesh: &<Self as >::SourceAsset) -> RenderAssetUsages`
  - `fn take_gpu_data(source: & mut <Self as >::SourceAsset, _previous_gpu_asset: Option<&Self>) -> Result<<Self as >::SourceAsset, AssetExtractionError>`
  - `fn byte_len(mesh: &<Self as >::SourceAsset) -> Option<usize>`
  - `fn prepare_asset(mesh: <Self as >::SourceAsset, _mesh_id: AssetId<<Self as >::SourceAsset>, (_render_device, _render_queue, mesh_vertex_buffer_layouts, _render_morph_targets_allocator): & mut SystemParamItem<<Self as >::Param>, _: Option<&Self>) -> Result<Self, PrepareAssetError<<Self as >::SourceAsset>>` - Converts the extracted mesh into a [`RenderMesh`].
  - `fn unload_asset(_mesh_id: AssetId<<Self as >::SourceAsset>, (_, _, _, _render_morph_targets_allocator): & mut SystemParamItem<<Self as >::Param>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_render::mesh::RenderMeshBufferInfo

*Enum*

The index/vertex buffer info of a [`RenderMesh`].

**Variants:**
- `Indexed{ count: u32, index_format: wgpu::IndexFormat }`
- `NonIndexed`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## Module: allocator

Manages mesh vertex and index buffers.



## Module: morph



## bevy_render::mesh::prepare_mesh_metadata_fallback_buffer

*Function*

```rust
fn prepare_mesh_metadata_fallback_buffer(commands: Commands, mesh_allocator: Res<crate::MeshAllocator>, metadata_fallback_mesh: Res<MeshMetadataFallbackMesh>)
```



