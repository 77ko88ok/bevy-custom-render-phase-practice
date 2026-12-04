**gltf_json > extensions > material**

# Module: extensions::material

## Contents

**Structs**

- [`AttenuationColor`](#attenuationcolor) - A colour in the inclusive range [[0.0; 3], [1.0; 3]] with a default value of [1.0; 3].
- [`AttenuationDistance`](#attenuationdistance) - A number in the inclusive range [0.0, +inf] with a default value of +inf.
- [`EmissiveStrength`](#emissivestrength)
- [`EmissiveStrengthFactor`](#emissivestrengthfactor) - A positive number with 1.0 as the default value.
- [`IndexOfRefraction`](#indexofrefraction) - A positive number with default value of 1.5
- [`Ior`](#ior)
- [`Material`](#material) - The material appearance of a primitive.
- [`NormalTexture`](#normaltexture) - Defines the normal texture of a material.
- [`OcclusionTexture`](#occlusiontexture) - Defines the occlusion texture of a material.
- [`PbrMetallicRoughness`](#pbrmetallicroughness) - A set of parameter values that are used to define the metallic-roughness
- [`Specular`](#specular)
- [`SpecularColorFactor`](#specularcolorfactor) - A colour in the inclusive range [[0.0; 3], [1.0; 3]] with a default value of [1.0; 3].
- [`SpecularFactor`](#specularfactor) - A number in the inclusive range [0.0, +inf] with a default value of 1.0.
- [`ThicknessFactor`](#thicknessfactor) - A number in the inclusive range [0.0, +inf] with a default value of 0.0.
- [`Transmission`](#transmission)
- [`TransmissionFactor`](#transmissionfactor) - A number in the inclusive range [0.0, 1.0] with a default value of 0.0.
- [`Unlit`](#unlit) - Empty struct that should be present for primitives which should not be shaded with the PBR shading model.
- [`Volume`](#volume)

---

## gltf_json::extensions::material::AttenuationColor

*Struct*

A colour in the inclusive range [[0.0; 3], [1.0; 3]] with a default value of [1.0; 3].

**Tuple Struct**: `([f32; 3])`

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



## gltf_json::extensions::material::AttenuationDistance

*Struct*

A number in the inclusive range [0.0, +inf] with a default value of +inf.

**Tuple Struct**: `(f32)`

**Traits:** Copy, Validate

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf_json::extensions::material::EmissiveStrength

*Struct*

**Fields:**
- `emissive_strength: EmissiveStrengthFactor` - The factor by which to scale the emissive factor or emissive texture.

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



## gltf_json::extensions::material::EmissiveStrengthFactor

*Struct*

A positive number with 1.0 as the default value.

**Tuple Struct**: `(f32)`

**Traits:** Copy, Validate

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## gltf_json::extensions::material::IndexOfRefraction

*Struct*

A positive number with default value of 1.5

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



## gltf_json::extensions::material::Ior

*Struct*

**Fields:**
- `ior: IndexOfRefraction` - The index of refraction.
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



## gltf_json::extensions::material::Material

*Struct*

The material appearance of a primitive.

**Fields:**
- `unlit: Option<Unlit>`
- `transmission: Option<Transmission>`
- `volume: Option<Volume>`
- `specular: Option<Specular>`
- `ior: Option<Ior>`
- `emissive_strength: Option<EmissiveStrength>`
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



## gltf_json::extensions::material::NormalTexture

*Struct*

Defines the normal texture of a material.

**Fields:**
- `others: serde_json::Map<String, serde_json::Value>`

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



## gltf_json::extensions::material::OcclusionTexture

*Struct*

Defines the occlusion texture of a material.

**Fields:**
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



## gltf_json::extensions::material::PbrMetallicRoughness

*Struct*

A set of parameter values that are used to define the metallic-roughness
material model from Physically-Based Rendering (PBR) methodology.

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



## gltf_json::extensions::material::Specular

*Struct*

**Fields:**
- `specular_factor: SpecularFactor` - The strength of the specular reflection.
- `specular_texture: Option<texture::Info>` - A texture that defines the strength of the specular reflection,
- `specular_color_factor: SpecularColorFactor` - The F0 color of the specular reflection (linear RGB).
- `specular_color_texture: Option<texture::Info>` - A texture that defines the F0 color of the specular reflection,
- `extras: crate::Extras` - Optional application specific data.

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



## gltf_json::extensions::material::SpecularColorFactor

*Struct*

A colour in the inclusive range [[0.0; 3], [1.0; 3]] with a default value of [1.0; 3].

**Tuple Struct**: `([f32; 3])`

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



## gltf_json::extensions::material::SpecularFactor

*Struct*

A number in the inclusive range [0.0, +inf] with a default value of 1.0.

**Tuple Struct**: `(f32)`

**Traits:** Copy, Validate

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## gltf_json::extensions::material::ThicknessFactor

*Struct*

A number in the inclusive range [0.0, +inf] with a default value of 0.0.

**Tuple Struct**: `(f32)`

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



## gltf_json::extensions::material::Transmission

*Struct*

**Fields:**
- `transmission_factor: TransmissionFactor` - The base percentage of light that is transmitted through the surface.
- `transmission_texture: Option<texture::Info>` - The transmission texture.
- `extras: crate::Extras` - Optional application specific data.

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



## gltf_json::extensions::material::TransmissionFactor

*Struct*

A number in the inclusive range [0.0, 1.0] with a default value of 0.0.

**Tuple Struct**: `(f32)`

**Traits:** Copy, Validate

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## gltf_json::extensions::material::Unlit

*Struct*

Empty struct that should be present for primitives which should not be shaded with the PBR shading model.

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



## gltf_json::extensions::material::Volume

*Struct*

**Fields:**
- `thickness_factor: ThicknessFactor` - The thickness of the volume beneath the surface. The value is
- `thickness_texture: Option<texture::Info>` - A texture that defines the thickness, stored in the G channel.
- `attenuation_distance: AttenuationDistance` - Density of the medium given as the average distance that light
- `attenuation_color: AttenuationColor` - The color that white light turns into due to absorption when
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



