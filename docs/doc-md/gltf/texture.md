**gltf > texture**

# Module: texture

## Contents

**Structs**

- [`Info`](#info) - A reference to a `Texture`.
- [`Sampler`](#sampler) - Texture sampler properties for filtering and wrapping modes.
- [`Texture`](#texture) - A texture and its sampler.
- [`TextureTransform`](#texturetransform) - Many techniques can be used to optimize resource usage for a 3d scene.

---

## gltf::texture::Info

*Struct*

A reference to a `Texture`.

**Generic Parameters:**
- 'a

**Methods:**

- `fn tex_coord(self: &Self) -> u32` - The set index of the texture's `TEXCOORD` attribute.
- `fn texture(self: &Self) -> Texture<'a>` - Returns the referenced `Texture`.
- `fn texture_transform(self: &Self) -> Option<TextureTransform<'a>>` - Returns texture transform information
- `fn extensions(self: &Self) -> Option<&Map<String, Value>>` - Returns extension data unknown to this crate version.
- `fn extension_value(self: &Self, ext_name: &str) -> Option<&Value>` - Queries extension data unknown to this crate version.
- `fn extras(self: &Self) -> &json::Extras` - Optional application specific data.

**Trait Implementations:**

- **AsRef**
  - `fn as_ref(self: &Self) -> &Texture<'a>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::texture::Sampler

*Struct*

Texture sampler properties for filtering and wrapping modes.

**Generic Parameters:**
- 'a

**Methods:**

- `fn index(self: &Self) -> Option<usize>` - Returns the internal JSON index if this `Sampler` was explicity defined.
- `fn mag_filter(self: &Self) -> Option<MagFilter>` - Magnification filter.
- `fn min_filter(self: &Self) -> Option<MinFilter>` - Minification filter.
- `fn name(self: &Self) -> Option<&str>` - Optional user-defined name for this object.
- `fn wrap_s(self: &Self) -> WrappingMode` - `s` wrapping mode.
- `fn wrap_t(self: &Self) -> WrappingMode` - `t` wrapping mode.
- `fn extensions(self: &Self) -> Option<&Map<String, Value>>` - Returns extension data unknown to this crate version.
- `fn extension_value(self: &Self, ext_name: &str) -> Option<&Value>` - Queries extension data unknown to this crate version.
- `fn extras(self: &Self) -> &json::Extras` - Optional application specific data.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## gltf::texture::Texture

*Struct*

A texture and its sampler.

**Generic Parameters:**
- 'a

**Methods:**

- `fn index(self: &Self) -> usize` - Returns the internal JSON index.
- `fn name(self: &Self) -> Option<&str>` - Optional user-defined name for this object.
- `fn sampler(self: &Self) -> Sampler<'a>` - Returns the sampler used by this texture.
- `fn source(self: &Self) -> image::Image<'a>` - Returns the image used by this texture.
- `fn extensions(self: &Self) -> Option<&Map<String, Value>>` - Returns extension data unknown to this crate version.
- `fn extension_value(self: &Self, ext_name: &str) -> Option<&Value>` - Queries extension data unknown to this crate version.
- `fn extras(self: &Self) -> &json::Extras` - Optional application specific data.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::texture::TextureTransform

*Struct*

Many techniques can be used to optimize resource usage for a 3d scene.
Chief among them is the ability to minimize the number of textures the GPU must load.
To achieve this, many engines encourage packing many objects' low-resolution textures into a single large texture atlas.
The region of the resulting atlas that corresponds with each object is then defined by vertical and horizontal offsets,
and the width and height of the region.

To support this use case, this extension adds `offset`, `rotation`, and `scale` properties to textureInfo structures.
These properties would typically be implemented as an affine transform on the UV coordinates.

**Generic Parameters:**
- 'a

**Methods:**

- `fn offset(self: &Self) -> [f32; 2]` - The offset of the UV coordinate origin as a factor of the texture dimensions.
- `fn rotation(self: &Self) -> f32` - Rotate the UVs by this many radians counter-clockwise around the origin.
- `fn scale(self: &Self) -> [f32; 2]` - The scale factor applied to the components of the UV coordinates.
- `fn tex_coord(self: &Self) -> Option<u32>` - Overrides the textureInfo texCoord value if supplied, and if this extension is supported.
- `fn extras(self: &Self) -> &json::Extras` - Optional application specific data.



