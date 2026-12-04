**bevy_render > mesh > morph**

# Module: mesh::morph

## Contents

**Structs**

- [`MorphTargetImage`](#morphtargetimage) - An image formatted for use with [`bevy_mesh::morph::MorphWeights`] for

**Enums**

- [`MorphTargetsResource`](#morphtargetsresource) - A reference to the resource in which morph displacements for a mesh are
- [`RenderMorphTargetAllocator`](#rendermorphtargetallocator) - Stores the images for all morph target displacement data, if the current

---

## bevy_render::mesh::morph::MorphTargetImage

*Struct*

An image formatted for use with [`bevy_mesh::morph::MorphWeights`] for
rendering the morph target, containing the vertex displacements.

We only use these if storage buffers aren't supported on the current
platform. Otherwise, we store the mesh displacements in a storage buffer,
managed by the mesh allocator.

**Fields:**
- `texture: crate::Texture` - The texture containing the vertex displacements.
- `texture_view: crate::TextureView` - A view into the texture, suitable for attaching to the vertex shader.

**Methods:**

- `fn new(render_device: &RenderDevice, render_queue: &RenderQueue, targets: &[MorphAttributes], vertex_count: usize) -> Result<Self, MorphBuildError>` - Generate textures for each morph target.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_render::mesh::morph::MorphTargetsResource

*Enum*

A reference to the resource in which morph displacements for a mesh are
stored.

**Generic Parameters:**
- 'a

**Variants:**
- `Texture(&'a crate::TextureView)` - The [`MorphTargetImage`].
- `Storage(&'a crate::Buffer)` - The slab containing the morph target displacements.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_render::mesh::morph::RenderMorphTargetAllocator

*Enum*

Stores the images for all morph target displacement data, if the current
platform doesn't support storage buffers.

If the current platform does support storage buffers, the mesh allocator
stores displacement data instead.

**Variants:**
- `Image{ mesh_id_to_image: bevy_platform::collections::HashMap<bevy_asset::AssetId<bevy_mesh::Mesh>, MorphTargetImage> }` - The variant used when the current platform doesn't support storage
- `Storage` - The variant used when the current platform does support storage buffers.

**Methods:**

- `fn allocate(self: & mut Self, render_device: &RenderDevice, render_queue: &RenderQueue, mesh_id: AssetId<Mesh>, targets: &[MorphAttributes], vertex_count: usize)` - Allocates morph target displacements for the given mesh.
- `fn free(self: & mut Self, mesh_id: AssetId<Mesh>)` - Frees the storage associated with morph target displacements for the
- `fn get_image(self: &Self, mesh_id: AssetId<Mesh>) -> Option<MorphTargetImage>` - Returns the [`MorphTargetImage`] containing the packed morph target

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn map_entities<M>(this: & mut Self, mapper: & mut M)`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **FromWorld**
  - `fn from_world(world: & mut World) -> RenderMorphTargetAllocator`



