**gltf_json > texture**

# Module: texture

## Contents

**Structs**

- [`Info`](#info) - Reference to a `Texture`.
- [`Sampler`](#sampler) - Texture sampler properties for filtering and wrapping modes.
- [`Texture`](#texture) - A texture and its sampler.

**Enums**

- [`MagFilter`](#magfilter) - Magnification filter.
- [`MinFilter`](#minfilter) - Minification filter.
- [`WrappingMode`](#wrappingmode) - Texture co-ordinate wrapping mode.

**Constants**

- [`CLAMP_TO_EDGE`](#clamp_to_edge) - Corresponds to `GL_CLAMP_TO_EDGE`.
- [`LINEAR`](#linear) - Corresponds to `GL_LINEAR`.
- [`LINEAR_MIPMAP_LINEAR`](#linear_mipmap_linear) - Corresponds to `GL_LINEAR_MIPMAP_LINEAR`.
- [`LINEAR_MIPMAP_NEAREST`](#linear_mipmap_nearest) - Corresponds to `GL_LINEAR_MIPMAP_NEAREST`.
- [`MIRRORED_REPEAT`](#mirrored_repeat) - Corresponds to `GL_MIRRORED_REPEAT`.
- [`NEAREST`](#nearest) - Corresponds to `GL_NEAREST`.
- [`NEAREST_MIPMAP_LINEAR`](#nearest_mipmap_linear) - Corresponds to `GL_NEAREST_MIPMAP_LINEAR`.
- [`NEAREST_MIPMAP_NEAREST`](#nearest_mipmap_nearest) - Corresponds to `GL_NEAREST_MIPMAP_NEAREST`.
- [`REPEAT`](#repeat) - Corresponds to `GL_REPEAT`.
- [`VALID_MAG_FILTERS`](#valid_mag_filters) - All valid magnification filters.
- [`VALID_MIN_FILTERS`](#valid_min_filters) - All valid minification filters.
- [`VALID_WRAPPING_MODES`](#valid_wrapping_modes) - All valid wrapping modes.

---

## gltf_json::texture::CLAMP_TO_EDGE

*Constant*: `u32`

Corresponds to `GL_CLAMP_TO_EDGE`.



## gltf_json::texture::Info

*Struct*

Reference to a `Texture`.

**Fields:**
- `index: crate::Index<Texture>` - The index of the texture.
- `tex_coord: u32` - The set index of the texture's `TEXCOORD` attribute.
- `extensions: Option<extensions::texture::Info>` - Extension specific data.
- `extras: crate::Extras` - Optional application specific data.

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Validate**
  - `fn validate<P, R>(self: &Self, _root: &crate::Root, _path: P, _report: & mut R)`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## gltf_json::texture::LINEAR

*Constant*: `u32`

Corresponds to `GL_LINEAR`.



## gltf_json::texture::LINEAR_MIPMAP_LINEAR

*Constant*: `u32`

Corresponds to `GL_LINEAR_MIPMAP_LINEAR`.



## gltf_json::texture::LINEAR_MIPMAP_NEAREST

*Constant*: `u32`

Corresponds to `GL_LINEAR_MIPMAP_NEAREST`.



## gltf_json::texture::MIRRORED_REPEAT

*Constant*: `u32`

Corresponds to `GL_MIRRORED_REPEAT`.



## gltf_json::texture::MagFilter

*Enum*

Magnification filter.

**Variants:**
- `Nearest` - Corresponds to `GL_NEAREST`.
- `Linear` - Corresponds to `GL_LINEAR`.

**Methods:**

- `fn as_gl_enum(self: &Self) -> u32` - OpenGL enum

**Traits:** Copy, Eq

**Trait Implementations:**

- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## gltf_json::texture::MinFilter

*Enum*

Minification filter.

**Variants:**
- `Nearest` - Corresponds to `GL_NEAREST`.
- `Linear` - Corresponds to `GL_LINEAR`.
- `NearestMipmapNearest` - Corresponds to `GL_NEAREST_MIPMAP_NEAREST`.
- `LinearMipmapNearest` - Corresponds to `GL_LINEAR_MIPMAP_NEAREST`.
- `NearestMipmapLinear` - Corresponds to `GL_NEAREST_MIPMAP_LINEAR`.
- `LinearMipmapLinear` - Corresponds to `GL_LINEAR_MIPMAP_LINEAR`.

**Methods:**

- `fn as_gl_enum(self: &Self) -> u32` - Returns the corresponding OpenGL enum value.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## gltf_json::texture::NEAREST

*Constant*: `u32`

Corresponds to `GL_NEAREST`.



## gltf_json::texture::NEAREST_MIPMAP_LINEAR

*Constant*: `u32`

Corresponds to `GL_NEAREST_MIPMAP_LINEAR`.



## gltf_json::texture::NEAREST_MIPMAP_NEAREST

*Constant*: `u32`

Corresponds to `GL_NEAREST_MIPMAP_NEAREST`.



## gltf_json::texture::REPEAT

*Constant*: `u32`

Corresponds to `GL_REPEAT`.



## gltf_json::texture::Sampler

*Struct*

Texture sampler properties for filtering and wrapping modes.

**Fields:**
- `mag_filter: Option<crate::validation::Checked<MagFilter>>` - Magnification filter.
- `min_filter: Option<crate::validation::Checked<MinFilter>>` - Minification filter.
- `name: Option<String>` - Optional user-defined name for this object.
- `wrap_s: crate::validation::Checked<WrappingMode>` - `s` wrapping mode.
- `wrap_t: crate::validation::Checked<WrappingMode>` - `t` wrapping mode.
- `extensions: Option<extensions::texture::Sampler>` - Extension specific data.
- `extras: crate::Extras` - Optional application specific data.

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



## gltf_json::texture::Texture

*Struct*

A texture and its sampler.

**Fields:**
- `name: Option<String>` - Optional user-defined name for this object.
- `sampler: Option<crate::Index<Sampler>>` - The index of the sampler used by this texture.
- `source: crate::Index<image::Image>` - The index of the image used by this texture.
- `extensions: Option<extensions::texture::Texture>` - Extension specific data.
- `extras: crate::Extras` - Optional application specific data.

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Validate**
  - `fn validate<P, R>(self: &Self, root: &crate::Root, path: P, report: & mut R)`



## gltf_json::texture::VALID_MAG_FILTERS

*Constant*: `&[u32]`

All valid magnification filters.



## gltf_json::texture::VALID_MIN_FILTERS

*Constant*: `&[u32]`

All valid minification filters.



## gltf_json::texture::VALID_WRAPPING_MODES

*Constant*: `&[u32]`

All valid wrapping modes.



## gltf_json::texture::WrappingMode

*Enum*

Texture co-ordinate wrapping mode.

**Variants:**
- `ClampToEdge` - Corresponds to `GL_CLAMP_TO_EDGE`.
- `MirroredRepeat` - Corresponds to `GL_MIRRORED_REPEAT`.
- `Repeat` - Corresponds to `GL_REPEAT`.

**Methods:**

- `fn as_gl_enum(self: &Self) -> u32` - Returns the corresponding OpenGL enum value.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Default**
  - `fn default() -> Self`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



