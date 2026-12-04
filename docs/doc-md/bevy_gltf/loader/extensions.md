**bevy_gltf > loader > extensions**

# Module: loader::extensions

## Contents

**Structs**

- [`GltfExtensionHandlers`](#gltfextensionhandlers) - Stores the `ErasedGltfExtensionHandler` implementations so that they

**Traits**

- [`ErasedGltfExtensionHandler`](#erasedgltfextensionhandler) - Type-erased version of [`GltfExtensionHandler`].
- [`GltfExtensionHandler`](#gltfextensionhandler) - glTF Extensions can attach data to any objects in a glTF file.

---

## bevy_gltf::loader::extensions::ErasedGltfExtensionHandler

*Trait*

Type-erased version of [`GltfExtensionHandler`].
This is used to store heterogeneous handlers in a collection.

**Methods:**

- `dyn_clone`: Required for dyn cloning
- `on_root`: Called when the "global" data for an extension
- `on_animation`: Called when an individual animation is processed
- `on_animations_collected`: Called when all animations have been collected.
- `on_texture`: Called when an individual texture is processed
- `on_material`: Called when an individual material is processed
- `on_gltf_primitive`: Called when an individual glTF primitive is processed
- `on_gltf_mesh`: Called when an individual glTF Mesh is processed
- `on_spawn_mesh_and_material`: Called when mesh and material are spawned as a single Entity
- `on_scene_completed`: Called when an individual Scene is done processing
- `on_gltf_node`: Called when a node is processed
- `on_spawn_light_directional`: Called when a `DirectionalLight` node is spawned
- `on_spawn_light_point`: Called when a `PointLight` node is spawned
- `on_spawn_light_spot`: Called when a `SpotLight` node is spawned



## bevy_gltf::loader::extensions::GltfExtensionHandler

*Trait*

glTF Extensions can attach data to any objects in a glTF file.
This is done by inserting data in the `extensions` sub-object, and
data in the extensions sub-object is keyed by the id of the extension.
For example: `KHR_materials_variants`, `EXT_meshopt_compression`, or `BEVY_my_tool`

A list of publicly known extensions and their ids can be found
in the [KhronosGroup/glTF](https://github.com/KhronosGroup/glTF/blob/main/extensions/README.md)
git repo. Vendors reserve prefixes, such as the `BEVY` prefix,
which is also listed in the [KhronosGroup repo](https://github.com/KhronosGroup/glTF/blob/main/extensions/Prefixes.md).

The `GltfExtensionHandler` trait should be implemented to participate in
processing glTF files as they load, and exposes glTF extension data via
a series of hook callbacks.

The type a `GltfExtensionHandler` is implemented for can define data
which will be cloned for each new glTF load. This enables stateful
handling of glTF extension data during a single load.

When loading a glTF file, a glTF object that could contain extension
data will cause the relevant hook to execute once per object.
Each invocation will receive all extension data, which is required because
many extensions require accessing data defined by other extensions.

The hooks are always called once, even if there is no extension data
This is useful for scenarios where additional extension data isn't
required, but processing should still happen.

**Methods:**

- `dyn_clone`: Required for dyn cloning
- `on_root`: Called when the "global" data for an extension
- `on_animation`: Called when an individual animation is processed
- `on_animations_collected`: Called when all animations have been collected.
- `on_texture`: Called when an individual texture is processed
- `on_material`: Called when an individual material is processed
- `on_gltf_primitive`: Called when an individual glTF primitive is processed
- `on_gltf_mesh`: Called when an individual glTF Mesh is processed
- `on_spawn_mesh_and_material`: mesh and material are spawned as a single Entity,
- `on_scene_completed`: Called when an individual Scene is done processing
- `on_gltf_node`: Called when a node is processed
- `on_spawn_light_directional`: Called with a `DirectionalLight` node is spawned
- `on_spawn_light_point`: Called with a `PointLight` node is spawned
- `on_spawn_light_spot`: Called with a `SpotLight` node is spawned



## bevy_gltf::loader::extensions::GltfExtensionHandlers

*Struct*

Stores the `ErasedGltfExtensionHandler` implementations so that they
can be added by users and also passed to the glTF loader

**Tuple Struct**: `(alloc::sync::Arc<async_lock::RwLock<Vec<Box<dyn ErasedGltfExtensionHandler>>>>)`

**Traits:** Resource

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



