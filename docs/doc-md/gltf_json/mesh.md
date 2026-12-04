**gltf_json > mesh**

# Module: mesh

## Contents

**Structs**

- [`Mesh`](#mesh) - A set of primitives to be rendered.
- [`MorphTarget`](#morphtarget) - A dictionary mapping attributes to their deviations in the Morph Target.
- [`Primitive`](#primitive) - Geometry to be rendered with the given material.

**Enums**

- [`Mode`](#mode) - The type of primitives to render.
- [`Semantic`](#semantic) - Vertex attribute semantic name.

**Constants**

- [`LINES`](#lines) - Corresponds to `GL_LINES`.
- [`LINE_LOOP`](#line_loop) - Corresponds to `GL_LINE_LOOP`.
- [`LINE_STRIP`](#line_strip) - Corresponds to `GL_LINE_STRIP`.
- [`POINTS`](#points) - Corresponds to `GL_POINTS`.
- [`TRIANGLES`](#triangles) - Corresponds to `GL_TRIANGLES`.
- [`TRIANGLE_FAN`](#triangle_fan) - Corresponds to `GL_TRIANGLE_FAN`.
- [`TRIANGLE_STRIP`](#triangle_strip) - Corresponds to `GL_TRIANGLE_STRIP`.
- [`VALID_MODES`](#valid_modes) - All valid primitive rendering modes.
- [`VALID_MORPH_TARGETS`](#valid_morph_targets) - All valid semantic names for Morph targets.

---

## gltf_json::mesh::LINES

*Constant*: `u32`

Corresponds to `GL_LINES`.



## gltf_json::mesh::LINE_LOOP

*Constant*: `u32`

Corresponds to `GL_LINE_LOOP`.



## gltf_json::mesh::LINE_STRIP

*Constant*: `u32`

Corresponds to `GL_LINE_STRIP`.



## gltf_json::mesh::Mesh

*Struct*

A set of primitives to be rendered.

A node can contain one or more meshes and its transform places the meshes in
the scene.

**Fields:**
- `extensions: Option<extensions::mesh::Mesh>` - Extension specific data.
- `extras: crate::Extras` - Optional application specific data.
- `name: Option<String>` - Optional user-defined name for this object.
- `primitives: Vec<Primitive>` - Defines the geometry to be renderered with a material.
- `weights: Option<Vec<f32>>` - Defines the weights to be applied to the morph targets.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Validate**
  - `fn validate<P, R>(self: &Self, _root: &crate::Root, _path: P, _report: & mut R)`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## gltf_json::mesh::Mode

*Enum*

The type of primitives to render.

**Variants:**
- `Points` - Corresponds to `GL_POINTS`.
- `Lines` - Corresponds to `GL_LINES`.
- `LineLoop` - Corresponds to `GL_LINE_LOOP`.
- `LineStrip` - Corresponds to `GL_LINE_STRIP`.
- `Triangles` - Corresponds to `GL_TRIANGLES`.
- `TriangleStrip` - Corresponds to `GL_TRIANGLE_STRIP`.
- `TriangleFan` - Corresponds to `GL_TRIANGLE_FAN`.

**Methods:**

- `fn as_gl_enum(self: Self) -> u32` - Returns the equivalent `GLenum`.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Default**
  - `fn default() -> Mode`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`



## gltf_json::mesh::MorphTarget

*Struct*

A dictionary mapping attributes to their deviations in the Morph Target.

**Fields:**
- `positions: Option<crate::Index<accessor::Accessor>>` - XYZ vertex position displacements of type `[f32; 3]`.
- `normals: Option<crate::Index<accessor::Accessor>>` - XYZ vertex normal displacements of type `[f32; 3]`.
- `tangents: Option<crate::Index<accessor::Accessor>>` - XYZ vertex tangent displacements of type `[f32; 3]`.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Validate**
  - `fn validate<P, R>(self: &Self, _root: &crate::Root, _path: P, _report: & mut R)`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## gltf_json::mesh::POINTS

*Constant*: `u32`

Corresponds to `GL_POINTS`.



## gltf_json::mesh::Primitive

*Struct*

Geometry to be rendered with the given material.

**Fields:**
- `attributes: std::collections::BTreeMap<crate::validation::Checked<Semantic>, crate::Index<accessor::Accessor>>` - Maps attribute semantic names to the `Accessor`s containing the
- `extensions: Option<extensions::mesh::Primitive>` - Extension specific data.
- `extras: crate::Extras` - Optional application specific data.
- `indices: Option<crate::Index<accessor::Accessor>>` - The index of the accessor that contains the indices.
- `material: Option<crate::Index<material::Material>>` - The index of the material to apply to this primitive when rendering
- `mode: crate::validation::Checked<Mode>` - The type of primitives to render.
- `targets: Option<Vec<MorphTarget>>` - An array of Morph Targets, each  Morph Target is a dictionary mapping

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Validate**
  - `fn validate<P, R>(self: &Self, _root: &crate::Root, _path: P, _report: & mut R)`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## gltf_json::mesh::Semantic

*Enum*

Vertex attribute semantic name.

**Variants:**
- `Extras(String)` - Extra attribute name.
- `Positions` - XYZ vertex positions.
- `Normals` - XYZ vertex normals.
- `Tangents` - XYZW vertex tangents where the `w` component is a sign value indicating the
- `Colors(u32)` - RGB or RGBA vertex color.
- `TexCoords(u32)` - UV texture co-ordinates.
- `Joints(u32)` - Joint indices.
- `Weights(u32)` - Joint weights.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ToString**
  - `fn to_string(self: &Self) -> String`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`



## gltf_json::mesh::TRIANGLES

*Constant*: `u32`

Corresponds to `GL_TRIANGLES`.



## gltf_json::mesh::TRIANGLE_FAN

*Constant*: `u32`

Corresponds to `GL_TRIANGLE_FAN`.



## gltf_json::mesh::TRIANGLE_STRIP

*Constant*: `u32`

Corresponds to `GL_TRIANGLE_STRIP`.



## gltf_json::mesh::VALID_MODES

*Constant*: `&[u32]`

All valid primitive rendering modes.



## gltf_json::mesh::VALID_MORPH_TARGETS

*Constant*: `&[&str]`

All valid semantic names for Morph targets.



