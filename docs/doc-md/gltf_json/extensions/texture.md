**gltf_json > extensions > texture**

# Module: extensions::texture

## Contents

**Structs**

- [`Info`](#info) - Reference to a `Texture`.
- [`Sampler`](#sampler) - Texture sampler properties for filtering and wrapping modes.
- [`Texture`](#texture) - A texture and its sampler.
- [`TextureTransform`](#texturetransform) - Many techniques can be used to optimize resource usage for a 3d scene.
- [`TextureTransformOffset`](#texturetransformoffset) - The offset of the UV coordinate origin as a factor of the texture dimensions.
- [`TextureTransformRotation`](#texturetransformrotation) - Rotate the UVs by this many radians counter-clockwise around the origin.
- [`TextureTransformScale`](#texturetransformscale) - The scale factor applied to the components of the UV coordinates.

---

## gltf_json::extensions::texture::Info

*Struct*

Reference to a `Texture`.

**Fields:**
- `texture_transform: Option<TextureTransform>`
- `others: serde_json::Map<String, serde_json::Value>`

**Trait Implementations:**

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
- **Clone**
  - `fn clone(self: &Self) -> Self`



## gltf_json::extensions::texture::Sampler

*Struct*

Texture sampler properties for filtering and wrapping modes.

**Fields:**
- `others: serde_json::Map<String, serde_json::Value>`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Validate**
  - `fn validate<P, R>(self: &Self, _root: &crate::Root, _path: P, _report: & mut R)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



## gltf_json::extensions::texture::Texture

*Struct*

A texture and its sampler.

**Fields:**
- `others: serde_json::Map<String, serde_json::Value>`

**Trait Implementations:**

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
- **Clone**
  - `fn clone(self: &Self) -> Self`



## gltf_json::extensions::texture::TextureTransform

*Struct*

Many techniques can be used to optimize resource usage for a 3d scene.
Chief among them is the ability to minimize the number of textures the GPU must load.
To achieve this, many engines encourage packing many objects' low-resolution textures into a single large texture atlas.
The region of the resulting atlas that corresponds with each object is then defined by vertical and horizontal offsets,
and the width and height of the region.

To support this use case, this extension adds `offset`, `rotation`, and `scale` properties to textureInfo structures.
These properties would typically be implemented as an affine transform on the UV coordinates.

**Fields:**
- `offset: TextureTransformOffset`
- `rotation: TextureTransformRotation` - Rotate the UVs by this many radians counter-clockwise around the origin.
- `scale: TextureTransformScale` - The scale factor applied to the components of the UV coordinates.
- `tex_coord: Option<u32>` - Overrides the textureInfo texCoord value if supplied, and if this extension is supported.
- `extras: crate::extras::Extras` - Optional application specific data.

**Trait Implementations:**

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
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf_json::extensions::texture::TextureTransformOffset

*Struct*

The offset of the UV coordinate origin as a factor of the texture dimensions.

**Tuple Struct**: `([f32; 2])`

**Traits:** Copy, Validate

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



## gltf_json::extensions::texture::TextureTransformRotation

*Struct*

Rotate the UVs by this many radians counter-clockwise around the origin.
This is equivalent to a similar rotation of the image clockwise.

**Tuple Struct**: `(f32)`

**Traits:** Copy, Validate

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



## gltf_json::extensions::texture::TextureTransformScale

*Struct*

The scale factor applied to the components of the UV coordinates.

**Tuple Struct**: `([f32; 2])`

**Traits:** Copy, Validate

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



