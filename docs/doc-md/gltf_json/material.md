**gltf_json > material**

# Module: material

## Contents

**Structs**

- [`AlphaCutoff`](#alphacutoff) - The alpha cutoff value of a material.
- [`EmissiveFactor`](#emissivefactor) - The emissive color of a material.
- [`Material`](#material) - The material appearance of a primitive.
- [`NormalTexture`](#normaltexture) - Defines the normal texture of a material.
- [`OcclusionTexture`](#occlusiontexture) - Defines the occlusion texture of a material.
- [`PbrBaseColorFactor`](#pbrbasecolorfactor) - The base color factor of a material.
- [`PbrMetallicRoughness`](#pbrmetallicroughness) - A set of parameter values that are used to define the metallic-roughness
- [`StrengthFactor`](#strengthfactor) - A number in the inclusive range [0.0, 1.0] with a default value of 1.0.

**Enums**

- [`AlphaMode`](#alphamode) - The alpha rendering mode of a material.

**Constants**

- [`VALID_ALPHA_MODES`](#valid_alpha_modes) - All valid alpha modes.

---

## gltf_json::material::AlphaCutoff

*Struct*

The alpha cutoff value of a material.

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



## gltf_json::material::AlphaMode

*Enum*

The alpha rendering mode of a material.

**Variants:**
- `Opaque` - The alpha value is ignored and the rendered output is fully opaque.
- `Mask` - The rendered output is either fully opaque or fully transparent depending on
- `Blend` - The alpha value is used, to determine the transparency of the rendered output.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`



## gltf_json::material::EmissiveFactor

*Struct*

The emissive color of a material.

**Tuple Struct**: `([f32; 3])`

**Traits:** Validate, Copy

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`



## gltf_json::material::Material

*Struct*

The material appearance of a primitive.

**Fields:**
- `alpha_cutoff: Option<AlphaCutoff>` - The alpha cutoff value of the material.
- `alpha_mode: crate::validation::Checked<AlphaMode>` - The alpha rendering mode of the material.
- `double_sided: bool` - Specifies whether the material is double-sided.
- `name: Option<String>` - Optional user-defined name for this object.
- `pbr_metallic_roughness: PbrMetallicRoughness` - A set of parameter values that are used to define the metallic-roughness
- `normal_texture: Option<NormalTexture>` - A tangent space normal map. The texture contains RGB components in linear
- `occlusion_texture: Option<OcclusionTexture>` - The occlusion map texture. The occlusion values are sampled from the R
- `emissive_texture: Option<texture::Info>` - The emissive map controls the color and intensity of the light being emitted
- `emissive_factor: EmissiveFactor` - The emissive color of the material.
- `extensions: Option<extensions::material::Material>` - Extension specific data.
- `extras: crate::Extras` - Optional application specific data.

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



## gltf_json::material::NormalTexture

*Struct*

Defines the normal texture of a material.

**Fields:**
- `index: crate::Index<texture::Texture>` - The index of the texture.
- `scale: f32` - The scalar multiplier applied to each normal vector of the texture.
- `tex_coord: u32` - The set index of the texture's `TEXCOORD` attribute.
- `extensions: Option<extensions::material::NormalTexture>` - Extension specific data.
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
  - `fn validate<P, R>(self: &Self, _root: &crate::Root, _path: P, _report: & mut R)`



## gltf_json::material::OcclusionTexture

*Struct*

Defines the occlusion texture of a material.

**Fields:**
- `index: crate::Index<texture::Texture>` - The index of the texture.
- `strength: StrengthFactor` - The scalar multiplier controlling the amount of occlusion applied.
- `tex_coord: u32` - The set index of the texture's `TEXCOORD` attribute.
- `extensions: Option<extensions::material::OcclusionTexture>` - Extension specific data.
- `extras: crate::Extras` - Optional application specific data.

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



## gltf_json::material::PbrBaseColorFactor

*Struct*

The base color factor of a material.

**Tuple Struct**: `([f32; 4])`

**Traits:** Validate, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



## gltf_json::material::PbrMetallicRoughness

*Struct*

A set of parameter values that are used to define the metallic-roughness
material model from Physically-Based Rendering (PBR) methodology.

**Fields:**
- `base_color_factor: PbrBaseColorFactor` - The material's base color factor.
- `base_color_texture: Option<texture::Info>` - The base color texture.
- `metallic_factor: StrengthFactor` - The metalness of the material.
- `roughness_factor: StrengthFactor` - The roughness of the material.
- `metallic_roughness_texture: Option<texture::Info>` - The metallic-roughness texture.
- `extensions: Option<extensions::material::PbrMetallicRoughness>` - Extension specific data.
- `extras: crate::Extras` - Optional application specific data.

**Trait Implementations:**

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
- **Default**
  - `fn default() -> Self`



## gltf_json::material::StrengthFactor

*Struct*

A number in the inclusive range [0.0, 1.0] with a default value of 1.0.

**Tuple Struct**: `(f32)`

**Traits:** Copy, Validate

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



## gltf_json::material::VALID_ALPHA_MODES

*Constant*: `&[&str]`

All valid alpha modes.



