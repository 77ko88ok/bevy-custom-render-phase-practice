**gltf > mesh**

# Module: mesh

## Contents

**Modules**

- [`iter`](#iter) - Iterators.
- [`util`](#util) - Utility functions.

**Structs**

- [`Bounds`](#bounds) - The minimum and maximum values for a generic accessor.
- [`Mesh`](#mesh) - A set of primitives to be rendered.
- [`MorphTarget`](#morphtarget) - A single morph target for a mesh primitive.
- [`Primitive`](#primitive) - Geometry to be rendered with the given material.
- [`Reader`](#reader) - Mesh primitive reader.

**Type Aliases**

- [`Attribute`](#attribute) - Vertex attribute data.
- [`BoundingBox`](#boundingbox) - Vertex position bounding box.

---

## gltf::mesh::Attribute

*Type Alias*: `(Semantic, crate::Accessor<'a>)`

Vertex attribute data.



## gltf::mesh::BoundingBox

*Type Alias*: `Bounds<[f32; 3]>`

Vertex position bounding box.



## gltf::mesh::Bounds

*Struct*

The minimum and maximum values for a generic accessor.

**Generic Parameters:**
- T

**Fields:**
- `min: T` - Minimum value.
- `max: T` - Maximum value.

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::mesh::Mesh

*Struct*

A set of primitives to be rendered.

**Generic Parameters:**
- 'a

**Methods:**

- `fn index(self: &Self) -> usize` - Returns the internal JSON index.
- `fn extensions(self: &Self) -> Option<&Map<String, Value>>` - Returns extension data unknown to this crate version.
- `fn extension_value(self: &Self, ext_name: &str) -> Option<&Value>` - Queries extension data unknown to this crate version.
- `fn extras(self: &Self) -> &'a json::Extras` - Optional application specific data.
- `fn name(self: &Self) -> Option<&'a str>` - Optional user-defined name for this object.
- `fn primitives(self: &Self) -> iter::Primitives<'a>` - Defines the geometry to be renderered with a material.
- `fn weights(self: &Self) -> Option<&'a [f32]>` - Defines the weights to be applied to the morph targets.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::mesh::MorphTarget

*Struct*

A single morph target for a mesh primitive.

**Generic Parameters:**
- 'a

**Methods:**

- `fn positions(self: &Self) -> Option<Accessor<'a>>` - Returns the XYZ vertex position displacements.
- `fn normals(self: &Self) -> Option<Accessor<'a>>` - Returns the XYZ vertex normal displacements.
- `fn tangents(self: &Self) -> Option<Accessor<'a>>` - Returns the XYZ vertex tangent displacements.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::mesh::Primitive

*Struct*

Geometry to be rendered with the given material.

**Generic Parameters:**
- 'a

**Methods:**

- `fn bounding_box(self: &Self) -> BoundingBox` - Returns the bounds of the `POSITION` vertex attribute.
- `fn extensions(self: &Self) -> Option<&Map<String, Value>>` - Returns extension data unknown to this crate version.
- `fn extension_value(self: &Self, ext_name: &str) -> Option<&Value>` - Queries extension data unknown to this crate version.
- `fn extras(self: &Self) -> &'a json::Extras` - Optional application specific data.
- `fn get(self: &Self, semantic: &Semantic) -> Option<Accessor<'a>>` - Return the accessor with the given semantic.
- `fn index(self: &Self) -> usize` - Returns the internal JSON index.
- `fn indices(self: &Self) -> Option<Accessor<'a>>` - Returns the accessor containing the primitive indices, if provided.
- `fn attributes(self: &Self) -> iter::Attributes<'a>` - Returns an `Iterator` that visits the vertex attributes.
- `fn material(self: &Self) -> Material<'a>` - Returns the material to apply to this primitive when rendering
- `fn mode(self: &Self) -> Mode` - The type of primitives to render.
- `fn morph_targets(self: &Self) -> iter::MorphTargets<'a>` - Returns an `Iterator` that visits the morph targets of the primitive.
- `fn reader<'s, F>(self: &'a Self, get_buffer_data: F) -> Reader<'a, 's, F>` - Constructs the primitive reader.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::mesh::Reader

*Struct*

Mesh primitive reader.

**Generic Parameters:**
- 'a
- 's
- F

**Methods:**

- `fn read_positions(self: &Self) -> Option<util::ReadPositions<'s>>` - Visits the vertex positions of a primitive.
- `fn read_normals(self: &Self) -> Option<util::ReadNormals<'s>>` - Visits the vertex normals of a primitive.
- `fn read_tangents(self: &Self) -> Option<util::ReadTangents<'s>>` - Visits the vertex tangents of a primitive.
- `fn read_colors(self: &Self, set: u32) -> Option<util::ReadColors<'s>>` - Visits the vertex colors of a primitive.
- `fn read_indices(self: &Self) -> Option<util::ReadIndices<'s>>` - Visits the vertex draw sequence of a primitive.
- `fn read_joints(self: &Self, set: u32) -> Option<util::ReadJoints<'s>>` - Visits the joint indices of the primitive.
- `fn read_tex_coords(self: &Self, set: u32) -> Option<util::ReadTexCoords<'s>>` - Visits the vertex texture co-ordinates of a primitive.
- `fn read_weights(self: &Self, set: u32) -> Option<util::ReadWeights<'s>>` - Visits the joint weights of the primitive.
- `fn read_morph_targets(self: &Self) -> util::ReadMorphTargets<'a, 's, F>` - Visits the morph targets of the primitive.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## Module: iter

Iterators.



## Module: util

Utility functions.



