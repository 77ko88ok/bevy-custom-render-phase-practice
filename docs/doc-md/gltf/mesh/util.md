**gltf > mesh > util**

# Module: mesh::util

## Contents

**Modules**

- [`colors`](#colors) - Casting iterator adapters for colors.
- [`indices`](#indices) - Casting iterator adapters for vertex indices.
- [`joints`](#joints) - Casting iterator adapters for joint indices.
- [`tex_coords`](#tex_coords) - Casting iterator adapters for texture co-ordinates.
- [`weights`](#weights) - Casting iterator adapters for node weights.

**Structs**

- [`ReadMorphTargets`](#readmorphtargets) - Morph targets.

**Enums**

- [`ReadColors`](#readcolors) - Vertex colors.
- [`ReadIndices`](#readindices) - Index data.
- [`ReadJoints`](#readjoints) - Vertex joints.
- [`ReadTexCoords`](#readtexcoords) - UV texture co-ordinates.
- [`ReadWeights`](#readweights) - Weights.

**Type Aliases**

- [`ReadNormalDisplacements`](#readnormaldisplacements) - XYZ vertex normal displacements of type `[f32; 3]`.
- [`ReadNormals`](#readnormals) - XYZ vertex normals of type `[f32; 3]`.
- [`ReadPositionDisplacements`](#readpositiondisplacements) - XYZ vertex position displacements of type `[f32; 3]`.
- [`ReadPositions`](#readpositions) - XYZ vertex positions of type `[f32; 3]`.
- [`ReadTangentDisplacements`](#readtangentdisplacements) - XYZ vertex tangent displacements.
- [`ReadTangents`](#readtangents) - XYZW vertex tangents of type `[f32; 4]` where the `w` component is a

---

## gltf::mesh::util::ReadColors

*Enum*

Vertex colors.

**Generic Parameters:**
- 'a

**Variants:**
- `RgbU8(crate::accessor::Iter<'a, [u8; 3]>)` - RGB vertex color of type `[u8; 3]>`.
- `RgbU16(crate::accessor::Iter<'a, [u16; 3]>)` - RGB vertex color of type `[u16; 3]>`.
- `RgbF32(crate::accessor::Iter<'a, [f32; 3]>)` - RGB vertex color of type `[f32; 3]`.
- `RgbaU8(crate::accessor::Iter<'a, [u8; 4]>)` - RGBA vertex color of type `[u8; 4]>`.
- `RgbaU16(crate::accessor::Iter<'a, [u16; 4]>)` - RGBA vertex color of type `[u16; 4]>`.
- `RgbaF32(crate::accessor::Iter<'a, [f32; 4]>)` - RGBA vertex color of type `[f32; 4]`.

**Methods:**

- `fn into_rgb_u8(self: Self) -> self::colors::CastingIter<'a, self::colors::RgbU8>` - Reinterpret colors as RGB u8, discarding alpha, if present.  Lossy if
- `fn into_rgb_u16(self: Self) -> self::colors::CastingIter<'a, self::colors::RgbU16>` - Reinterpret colors as RGB u16, discarding alpha, if present.  Lossy if
- `fn into_rgb_f32(self: Self) -> self::colors::CastingIter<'a, self::colors::RgbF32>` - Reinterpret colors as RGB f32, discarding alpha, if present.  Lossy if
- `fn into_rgba_u8(self: Self) -> self::colors::CastingIter<'a, self::colors::RgbaU8>` - Reinterpret colors as RGBA u8, with default alpha 255.  Lossy if the
- `fn into_rgba_u16(self: Self) -> self::colors::CastingIter<'a, self::colors::RgbaU16>` - Reinterpret colors as RGBA u16, with default alpha 65535.  Lossy if the
- `fn into_rgba_f32(self: Self) -> self::colors::CastingIter<'a, self::colors::RgbaF32>` - Reinterpret colors as RGBA f32, with default alpha 1.0.  Lossy if the

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## gltf::mesh::util::ReadIndices

*Enum*

Index data.

**Generic Parameters:**
- 'a

**Variants:**
- `U8(crate::accessor::Iter<'a, u8>)` - Index data of type U8
- `U16(crate::accessor::Iter<'a, u16>)` - Index data of type U16
- `U32(crate::accessor::Iter<'a, u32>)` - Index data of type U32

**Methods:**

- `fn into_u32(self: Self) -> self::indices::CastingIter<'a, self::indices::U32>` - Reinterpret indices as u32, which can fit any possible index.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::mesh::util::ReadJoints

*Enum*

Vertex joints.

**Generic Parameters:**
- 'a

**Variants:**
- `U8(crate::accessor::Iter<'a, [u8; 4]>)` - Joints of type `[u8; 4]`.
- `U16(crate::accessor::Iter<'a, [u16; 4]>)` - Joints of type `[u16; 4]`.

**Methods:**

- `fn into_u16(self: Self) -> self::joints::CastingIter<'a, self::joints::U16>` - Reinterpret joints as u16, which can fit any possible joint.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::mesh::util::ReadMorphTargets

*Struct*

Morph targets.

**Generic Parameters:**
- 'a
- 's
- F

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## gltf::mesh::util::ReadNormalDisplacements

*Type Alias*: `crate::accessor::Iter<'a, [f32; 3]>`

XYZ vertex normal displacements of type `[f32; 3]`.



## gltf::mesh::util::ReadNormals

*Type Alias*: `crate::accessor::Iter<'a, [f32; 3]>`

XYZ vertex normals of type `[f32; 3]`.



## gltf::mesh::util::ReadPositionDisplacements

*Type Alias*: `crate::accessor::Iter<'a, [f32; 3]>`

XYZ vertex position displacements of type `[f32; 3]`.



## gltf::mesh::util::ReadPositions

*Type Alias*: `crate::accessor::Iter<'a, [f32; 3]>`

XYZ vertex positions of type `[f32; 3]`.



## gltf::mesh::util::ReadTangentDisplacements

*Type Alias*: `crate::accessor::Iter<'a, [f32; 3]>`

XYZ vertex tangent displacements.



## gltf::mesh::util::ReadTangents

*Type Alias*: `crate::accessor::Iter<'a, [f32; 4]>`

XYZW vertex tangents of type `[f32; 4]` where the `w` component is a
sign value (-1 or +1) indicating the handedness of the tangent basis.



## gltf::mesh::util::ReadTexCoords

*Enum*

UV texture co-ordinates.

**Generic Parameters:**
- 'a

**Variants:**
- `U8(crate::accessor::Iter<'a, [u8; 2]>)` - UV texture co-ordinates of type `[u8; 2]>`.
- `U16(crate::accessor::Iter<'a, [u16; 2]>)` - UV texture co-ordinates of type `[u16; 2]>`.
- `F32(crate::accessor::Iter<'a, [f32; 2]>)` - UV texture co-ordinates of type `[f32; 2]`.

**Methods:**

- `fn into_u8(self: Self) -> self::tex_coords::CastingIter<'a, self::tex_coords::U8>` - Reinterpret texture coordinates as u8.  Lossy if the underlying iterator
- `fn into_u16(self: Self) -> self::tex_coords::CastingIter<'a, self::tex_coords::U16>` - Reinterpret texture coordinates as u16.  Lossy if the underlying
- `fn into_f32(self: Self) -> self::tex_coords::CastingIter<'a, self::tex_coords::F32>` - Reinterpret texture coordinates as f32.  Lossy if the underlying

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::mesh::util::ReadWeights

*Enum*

Weights.

**Generic Parameters:**
- 'a

**Variants:**
- `U8(crate::accessor::Iter<'a, [u8; 4]>)` - Weights of type `[u8; 4]`.
- `U16(crate::accessor::Iter<'a, [u16; 4]>)` - Weights of type `[u16; 4]`.
- `F32(crate::accessor::Iter<'a, [f32; 4]>)` - Weights of type `[f32; 4]`.

**Methods:**

- `fn into_u8(self: Self) -> self::weights::CastingIter<'a, self::weights::U8>` - Reinterpret weights as u8.  Lossy if the underlying iterator yields u16
- `fn into_u16(self: Self) -> self::weights::CastingIter<'a, self::weights::U16>` - Reinterpret weights as u16.  Lossy if the underlying iterator yields
- `fn into_f32(self: Self) -> self::weights::CastingIter<'a, self::weights::F32>` - Reinterpret weights as f32.  Lossy if the underlying iterator yields

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## Module: colors

Casting iterator adapters for colors.



## Module: indices

Casting iterator adapters for vertex indices.



## Module: joints

Casting iterator adapters for joint indices.



## Module: tex_coords

Casting iterator adapters for texture co-ordinates.



## Module: weights

Casting iterator adapters for node weights.



