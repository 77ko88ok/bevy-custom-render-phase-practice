**bevy_gltf**

# Module: bevy_gltf

## Contents

**Modules**

- [`convert_coordinates`](#convert_coordinates) - Utilities for converting from glTF's [standard coordinate system](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#coordinate-system-and-units)
- [`prelude`](#prelude) - The glTF prelude.
- [`vertex_attributes`](#vertex_attributes) - A set of utilities for accessing and converting vertex attribute data

**Structs**

- [`DefaultGltfImageSampler`](#defaultgltfimagesampler) - Stores default [`ImageSamplerDescriptor`] in main world.
- [`GltfPlugin`](#gltfplugin) - Adds support for glTF file loading to the app.

**Enums**

- [`GltfSkinnedMeshBoundsPolicy`](#gltfskinnedmeshboundspolicy) - Controls the bounds related components that are assigned to skinned mesh

---

## bevy_gltf::DefaultGltfImageSampler

*Struct*

Stores default [`ImageSamplerDescriptor`] in main world.

**Tuple Struct**: `()`

**Methods:**

- `fn new(descriptor: &ImageSamplerDescriptor) -> Self` - Creates a new [`DefaultGltfImageSampler`].
- `fn get(self: &Self) -> ImageSamplerDescriptor` - Returns the current default [`ImageSamplerDescriptor`].
- `fn get_internal(self: &Self) -> Arc<Mutex<ImageSamplerDescriptor>>` - Makes a clone of internal [`Arc`] pointer.
- `fn set(self: &Self, descriptor: &ImageSamplerDescriptor)` - Replaces default [`ImageSamplerDescriptor`].

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_gltf::GltfPlugin

*Struct*

Adds support for glTF file loading to the app.

**Fields:**
- `default_sampler: bevy_image::ImageSamplerDescriptor` - The default image sampler to lay glTF sampler data on top of.
- `convert_coordinates: crate::convert_coordinates::GltfConvertCoordinates` - The default glTF coordinate conversion setting. This can be overridden
- `custom_vertex_attributes: bevy_platform::collections::HashMap<Box<str>, bevy_mesh::MeshVertexAttribute>` - Registry for custom vertex attributes.
- `skinned_mesh_bounds_policy: GltfSkinnedMeshBoundsPolicy` - The default policy for skinned mesh bounds. Can be overridden by
- `mesh_compression: bevy_mesh::MeshCompressionArgs` - Mesh attribute compression arguments applied when loading meshes.

**Methods:**

- `fn add_custom_vertex_attribute(self: Self, name: &str, attribute: MeshVertexAttribute) -> Self` - Register a custom vertex attribute so that it is recognized when loading a glTF file with the [`GltfLoader`].

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
  - `fn finish(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



## bevy_gltf::GltfSkinnedMeshBoundsPolicy

*Enum*

Controls the bounds related components that are assigned to skinned mesh
entities. These components are used by systems like frustum culling.

**Variants:**
- `BindPose` - Skinned meshes are assigned an `Aabb` component calculated from the bind
- `Dynamic` - Skinned meshes are created with [`SkinnedMeshBounds`](bevy_mesh::skinning::SkinnedMeshBounds)
- `NoFrustumCulling` - Same as `BindPose`, but also assign a `NoFrustumCulling` component. That

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



## Module: convert_coordinates

Utilities for converting from glTF's [standard coordinate system](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#coordinate-system-and-units)
to Bevy's.



## Module: prelude

The glTF prelude.

This includes the most common types in this crate, re-exported for your convenience.



## Module: vertex_attributes

A set of utilities for accessing and converting vertex attribute data



