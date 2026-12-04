**gltf_json > scene**

# Module: scene

## Contents

**Structs**

- [`Node`](#node) - A node in the node hierarchy.  When the node contains `skin`, all
- [`Scene`](#scene) - The root `Node`s of a scene.
- [`UnitQuaternion`](#unitquaternion) - Unit quaternion rotation in the order (x, y, z, w), where w is the scalar.

---

## gltf_json::scene::Node

*Struct*

A node in the node hierarchy.  When the node contains `skin`, all
`mesh.primitives` must contain `JOINTS_0` and `WEIGHTS_0` attributes.
A node can have either a `matrix` or any combination of
`translation`/`rotation`/`scale` (TRS) properties. TRS properties are converted
to matrices and postmultiplied in the `T * R * S` order to compose the
transformation matrix; first the scale is applied to the vertices, then the
rotation, and then the translation. If none are provided, the transform is the
identity. When a node is targeted for animation (referenced by an
animation.channel.target), only TRS properties may be present; `matrix` will not
be present.

**Fields:**
- `camera: Option<crate::Index<camera::Camera>>` - The index of the camera referenced by this node.
- `children: Option<Vec<crate::Index<scene::Node>>>` - The indices of this node's children.
- `extensions: Option<extensions::scene::Node>` - Extension specific data.
- `extras: crate::Extras` - Optional application specific data.
- `matrix: Option<[f32; 16]>` - 4x4 column-major transformation matrix.
- `mesh: Option<crate::Index<mesh::Mesh>>` - The index of the mesh in this node.
- `name: Option<String>` - Optional user-defined name for this object.
- `rotation: Option<UnitQuaternion>` - The node's unit quaternion rotation in the order (x, y, z, w), where w is
- `scale: Option<[f32; 3]>` - The node's non-uniform scale.
- `translation: Option<[f32; 3]>` - The node's translation.
- `skin: Option<crate::Index<skin::Skin>>` - The index of the skin referenced by this node.
- `weights: Option<Vec<f32>>` - The weights of the instantiated Morph Target. Number of elements must match

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **Validate**
  - `fn validate<P, R>(self: &Self, _root: &crate::Root, _path: P, _report: & mut R)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## gltf_json::scene::Scene

*Struct*

The root `Node`s of a scene.

**Fields:**
- `extensions: Option<extensions::scene::Scene>` - Extension specific data.
- `extras: crate::Extras` - Optional application specific data.
- `name: Option<String>` - Optional user-defined name for this object.
- `nodes: Vec<crate::Index<Node>>` - The indices of each root node.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Validate**
  - `fn validate<P, R>(self: &Self, _root: &crate::Root, _path: P, _report: & mut R)`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



## gltf_json::scene::UnitQuaternion

*Struct*

Unit quaternion rotation in the order (x, y, z, w), where w is the scalar.

**Tuple Struct**: `([f32; 4])`

**Traits:** Validate, Copy

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



