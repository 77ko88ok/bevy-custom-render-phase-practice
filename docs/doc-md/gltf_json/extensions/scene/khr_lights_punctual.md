**gltf_json > extensions > scene > khr_lights_punctual**

# Module: extensions::scene::khr_lights_punctual

## Contents

**Structs**

- [`KhrLightsPunctual`](#khrlightspunctual)
- [`Light`](#light)
- [`Spot`](#spot) - Spot light parameters.

**Enums**

- [`Type`](#type) - Specifies the light type.

**Constants**

- [`VALID_TYPES`](#valid_types) - All valid light types.

---

## gltf_json::extensions::scene::khr_lights_punctual::KhrLightsPunctual

*Struct*

**Fields:**
- `light: crate::Index<Light>`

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



## gltf_json::extensions::scene::khr_lights_punctual::Light

*Struct*

**Fields:**
- `color: [f32; 3]` - Color of the light source.
- `extensions: Option<std::boxed::Box<serde_json::value::RawValue>>` - Extension specific data.
- `extras: crate::Extras` - Optional application specific data.
- `intensity: f32` - Intensity of the light source. `point` and `spot` lights use luminous intensity
- `name: Option<String>` - Optional user-defined name for this object.
- `range: Option<f32>` - A distance cutoff at which the light's intensity may be considered to have reached
- `spot: Option<Spot>` - Spot light parameters.
- `type_: crate::validation::Checked<Type>` - Specifies the light type.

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



## gltf_json::extensions::scene::khr_lights_punctual::Spot

*Struct*

Spot light parameters.

**Fields:**
- `inner_cone_angle: f32` - Angle in radians from centre of spotlight where falloff begins.
- `outer_cone_angle: f32` - Angle in radians from centre of spotlight where falloff ends.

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



## gltf_json::extensions::scene::khr_lights_punctual::Type

*Enum*

Specifies the light type.

**Variants:**
- `Directional` - Directional lights act as though they are infinitely far away and emit light in
- `Point` - Point lights emit light in all directions from their position in space; rotation
- `Spot` - Spot lights emit light in a cone in the direction of the local -z axis. The angle

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`



## gltf_json::extensions::scene::khr_lights_punctual::VALID_TYPES

*Constant*: `&[&str]`

All valid light types.



