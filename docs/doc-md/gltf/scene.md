**gltf > scene**

# Module: scene

## Contents

**Modules**

- [`iter`](#iter) - Iterators.

**Structs**

- [`Node`](#node) - A node in the node hierarchy.
- [`Scene`](#scene) - The root nodes of a scene.

**Enums**

- [`Transform`](#transform) - The transform for a `Node`.

---

## gltf::scene::Node

*Struct*

A node in the node hierarchy.

When a node contains a skin, all its meshes contain `JOINTS_0` and `WEIGHTS_0`
attributes.

**Generic Parameters:**
- 'a

**Methods:**

- `fn index(self: &Self) -> usize` - Returns the internal JSON index.
- `fn camera(self: &Self) -> Option<Camera<'a>>` - Returns the camera referenced by this node.
- `fn children(self: &Self) -> iter::Children<'a>` - Returns an `Iterator` that visits the node's children.
- `fn extensions(self: &Self) -> Option<&Map<String, Value>>` - Returns extension data unknown to this crate version.
- `fn extension_value(self: &Self, ext_name: &str) -> Option<&Value>` - Queries extension data unknown to this crate version.
- `fn extras(self: &Self) -> &'a json::Extras` - Optional application specific data.
- `fn light(self: &Self) -> Option<crate::khr_lights_punctual::Light<'a>>` - Returns the light at this node as defined by the `KHR_lights_punctual` extension.
- `fn mesh(self: &Self) -> Option<Mesh<'a>>` - Returns the mesh referenced by this node.
- `fn name(self: &Self) -> Option<&'a str>` - Optional user-defined name for this object.
- `fn transform(self: &Self) -> Transform` - Returns the node's transform.
- `fn skin(self: &Self) -> Option<Skin<'a>>` - Returns the skin referenced by this node.
- `fn weights(self: &Self) -> Option<&'a [f32]>` - Returns the weights of the instantiated morph target.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::scene::Scene

*Struct*

The root nodes of a scene.

**Generic Parameters:**
- 'a

**Methods:**

- `fn index(self: &Self) -> usize` - Returns the internal JSON index.
- `fn extensions(self: &Self) -> Option<&Map<String, Value>>` - Returns extension data unknown to this crate version.
- `fn extension_value(self: &Self, ext_name: &str) -> Option<&Value>` - Queries extension data unknown to this crate version.
- `fn extras(self: &Self) -> &'a json::Extras` - Optional application specific data.
- `fn name(self: &Self) -> Option<&'a str>` - Optional user-defined name for this object.
- `fn nodes(self: &Self) -> iter::Nodes<'a>` - Returns an `Iterator` that visits each root node of the scene.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::scene::Transform

*Enum*

The transform for a `Node`.

**Variants:**
- `Matrix{ matrix: [[f32; 4]; 4] }` - 4x4 transformation matrix in column-major order.
- `Decomposed{ translation: [f32; 3], rotation: [f32; 4], scale: [f32; 3] }` - Decomposed TRS properties.

**Methods:**

- `fn matrix(self: Self) -> [[f32; 4]; 4]` - Returns the matrix representation of this transform.
- `fn decomposed(self: Self) -> ([f32; 3], [f32; 4], [f32; 3])` - Returns a decomposed representation of this transform.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## Module: iter

Iterators.



