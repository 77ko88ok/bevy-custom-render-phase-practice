**gltf_json > animation**

# Module: animation

## Contents

**Structs**

- [`Animation`](#animation) - A keyframe animation.
- [`Channel`](#channel) - Targets an animation's sampler at a node's property.
- [`Sampler`](#sampler) - Defines a keyframe graph but not its target.
- [`Target`](#target) - The index of the node and TRS property that an animation channel targets.

**Enums**

- [`Interpolation`](#interpolation) - Specifies an interpolation algorithm.
- [`Property`](#property) - Specifies a property to animate.

**Constants**

- [`VALID_INTERPOLATIONS`](#valid_interpolations) - All valid animation interpolation algorithms.
- [`VALID_PROPERTIES`](#valid_properties) - All valid animation property names.

---

## gltf_json::animation::Animation

*Struct*

A keyframe animation.

**Fields:**
- `extensions: Option<extensions::animation::Animation>` - Extension specific data.
- `extras: crate::Extras` - Optional application specific data.
- `channels: Vec<Channel>` - An array of channels, each of which targets an animation's sampler at a
- `name: Option<String>` - Optional user-defined name for this object.
- `samplers: Vec<Sampler>` - An array of samplers that combine input and output accessors with an

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Validate**
  - `fn validate<P, R>(self: &Self, root: &Root, path: P, report: & mut R)`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



## gltf_json::animation::Channel

*Struct*

Targets an animation's sampler at a node's property.

**Fields:**
- `sampler: crate::Index<Sampler>` - The index of a sampler in this animation used to compute the value for the
- `target: Target` - The index of the node and TRS property to target.
- `extensions: Option<extensions::animation::Channel>` - Extension specific data.
- `extras: crate::Extras` - Optional application specific data.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## gltf_json::animation::Interpolation

*Enum*

Specifies an interpolation algorithm.

**Variants:**
- `Linear` - Linear interpolation.
- `Step` - Step interpolation.
- `CubicSpline` - Cubic spline interpolation.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## gltf_json::animation::Property

*Enum*

Specifies a property to animate.

**Variants:**
- `Translation` - XYZ translation vector.
- `Rotation` - XYZW rotation quaternion.
- `Scale` - XYZ scale vector.
- `MorphTargetWeights` - Weights of morph targets.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## gltf_json::animation::Sampler

*Struct*

Defines a keyframe graph but not its target.

**Fields:**
- `extensions: Option<extensions::animation::Sampler>` - Extension specific data.
- `extras: crate::Extras` - Optional application specific data.
- `input: crate::Index<accessor::Accessor>` - The index of an accessor containing keyframe input values, e.g., time.
- `interpolation: crate::validation::Checked<Interpolation>` - The interpolation algorithm.
- `output: crate::Index<accessor::Accessor>` - The index of an accessor containing keyframe output values.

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



## gltf_json::animation::Target

*Struct*

The index of the node and TRS property that an animation channel targets.

**Fields:**
- `extensions: Option<extensions::animation::Target>` - Extension specific data.
- `extras: crate::Extras` - Optional application specific data.
- `node: crate::Index<scene::Node>` - The index of the node to target.
- `path: crate::validation::Checked<Property>` - The name of the node's property to modify or the 'weights' of the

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



## gltf_json::animation::VALID_INTERPOLATIONS

*Constant*: `&[&str]`

All valid animation interpolation algorithms.



## gltf_json::animation::VALID_PROPERTIES

*Constant*: `&[&str]`

All valid animation property names.



