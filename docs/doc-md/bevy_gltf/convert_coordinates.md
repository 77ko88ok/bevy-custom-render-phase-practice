**bevy_gltf > convert_coordinates**

# Module: convert_coordinates

## Contents

**Structs**

- [`GltfConvertCoordinates`](#gltfconvertcoordinates) - Options for converting scenes and assets from glTF's [standard coordinate system](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#coordinate-system-and-units)

---

## bevy_gltf::convert_coordinates::GltfConvertCoordinates

*Struct*

Options for converting scenes and assets from glTF's [standard coordinate system](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#coordinate-system-and-units)
(+Z forward) to Bevy's coordinate system (-Z forward).

_CAUTION: This is an experimental feature. Behavior may change in future versions._

The exact coordinate system conversion is as follows:

- glTF:
  - forward: +Z
  - up: +Y
  - right: -X
- Bevy:
  - forward: -Z
  - up: +Y
  - right: +X

Cameras and lights are an exception - they already use Bevy's coordinate
system. This means cameras and lights will match Bevy's forward even if
conversion is disabled.

If a glTF file uses the standard coordinate system, then the conversion
options will behave like so:

- `rotate_scene_entity` will make the glTF's scene forward align with the [`Transform::forward`]
  of the entity with the [`WorldInstance`](bevy_world_serialization::WorldInstance) component.
- `rotate_meshes` will do the same for entities with a `Mesh3d` component.

Other entities in the scene are not converted, so their forward may not
match `Transform::forward`. In particular, the entities that correspond to
glTF nodes are not converted.

**Fields:**
- `rotate_scene_entity: bool` - If true, convert scenes by rotating the top-level transform of the scene entity.
- `rotate_meshes: bool` - If true, convert mesh assets and skinned mesh bind poses.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



