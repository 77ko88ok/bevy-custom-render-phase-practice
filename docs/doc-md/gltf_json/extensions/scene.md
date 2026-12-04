**gltf_json > extensions > scene**

# Module: extensions::scene

## Contents

**Modules**

- [`khr_lights_punctual`](#khr_lights_punctual)

**Structs**

- [`Node`](#node) - A node in the node hierarchy.  When the node contains `skin`, all
- [`Scene`](#scene) - The root `Node`s of a scene.

---

## gltf_json::extensions::scene::Node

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
- `khr_lights_punctual: Option<khr_lights_punctual::KhrLightsPunctual>`
- `others: serde_json::Map<String, serde_json::Value>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **Validate**
  - `fn validate<P, R>(self: &Self, _root: &crate::Root, _path: P, _report: & mut R)`



## gltf_json::extensions::scene::Scene

*Struct*

The root `Node`s of a scene.

**Fields:**
- `others: serde_json::Map<String, serde_json::Value>`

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



## Module: khr_lights_punctual



