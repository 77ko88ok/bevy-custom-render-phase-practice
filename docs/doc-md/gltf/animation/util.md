**gltf > animation > util**

# Module: animation::util

## Contents

**Modules**

- [`morph_target_weights`](#morph_target_weights) - Casting iterator adapters for morph target weights.
- [`rotations`](#rotations) - Casting iterator adapters for rotations.

**Structs**

- [`Reader`](#reader) - Animation channel reader.

**Enums**

- [`MorphTargetWeights`](#morphtargetweights) - Morph-target weight animations.
- [`ReadOutputs`](#readoutputs) - Animation output sampler values.
- [`Rotations`](#rotations) - Rotation animations

**Type Aliases**

- [`ReadInputs`](#readinputs) - Animation input sampler values of type `f32`.
- [`Scales`](#scales) - Animation output sampler values of type `[f32; 3]`.
- [`Translations`](#translations) - Animation output sampler values of type `[f32; 3]`.

---

## gltf::animation::util::MorphTargetWeights

*Enum*

Morph-target weight animations.

**Generic Parameters:**
- 'a

**Variants:**
- `I8(accessor::Iter<'a, i8>)` - Weights of type `i8`.
- `U8(accessor::Iter<'a, u8>)` - Weights of type `u8`.
- `I16(accessor::Iter<'a, i16>)` - Weights of type `i16`.
- `U16(accessor::Iter<'a, u16>)` - Weights of type `u16`.
- `F32(accessor::Iter<'a, f32>)` - Weights of type `f32`.

**Methods:**

- `fn into_i8(self: Self) -> morph_target_weights::CastingIter<'a, morph_target_weights::I8>` - Reinterpret morph weights as u16.  Lossy if underlying iterator yields
- `fn into_u8(self: Self) -> morph_target_weights::CastingIter<'a, morph_target_weights::U8>` - Reinterpret morph weights as u16.  Lossy if underlying iterator yields
- `fn into_i16(self: Self) -> morph_target_weights::CastingIter<'a, morph_target_weights::I16>` - Reinterpret morph weights as u16.  Lossy if underlying iterator yields
- `fn into_u16(self: Self) -> morph_target_weights::CastingIter<'a, morph_target_weights::U16>` - Reinterpret morph weights as u16.  Lossy if underlying iterator yields
- `fn into_f32(self: Self) -> morph_target_weights::CastingIter<'a, morph_target_weights::F32>` - Reinterpret morph weights as f32.  Lossy if underlying iterator yields

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## gltf::animation::util::ReadInputs

*Type Alias*: `accessor::Iter<'a, f32>`

Animation input sampler values of type `f32`.



## gltf::animation::util::ReadOutputs

*Enum*

Animation output sampler values.

**Generic Parameters:**
- 'a

**Variants:**
- `Translations(Translations<'a>)` - XYZ translations of type `[f32; 3]`.
- `Rotations(Rotations<'a>)` - Rotation animations.
- `Scales(Scales<'a>)` - XYZ scales of type `[f32; 3]`.
- `MorphTargetWeights(MorphTargetWeights<'a>)` - Morph target animations.



## gltf::animation::util::Reader

*Struct*

Animation channel reader.

**Generic Parameters:**
- 'a
- 's
- F

**Methods:**

- `fn read_inputs(self: &Self) -> Option<ReadInputs<'s>>` - Visits the input samples of a channel.
- `fn read_outputs(self: &Self) -> Option<ReadOutputs<'s>>` - Visits the output samples of a channel.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::animation::util::Rotations

*Enum*

Rotation animations

**Generic Parameters:**
- 'a

**Variants:**
- `I8(accessor::Iter<'a, [i8; 4]>)` - Rotations of type `[i8; 4]`.
- `U8(accessor::Iter<'a, [u8; 4]>)` - Rotations of type `[u8; 4]`.
- `I16(accessor::Iter<'a, [i16; 4]>)` - Rotations of type `[i16; 4]`.
- `U16(accessor::Iter<'a, [u16; 4]>)` - Rotations of type `[u16; 4]`.
- `F32(accessor::Iter<'a, [f32; 4]>)` - Rotations of type `[f32; 4]`.

**Methods:**

- `fn into_i8(self: Self) -> rotations::CastingIter<'a, rotations::I8>` - Reinterpret rotations as u16.  Lossy if underlying iterator yields u8,
- `fn into_u8(self: Self) -> rotations::CastingIter<'a, rotations::U8>` - Reinterpret rotations as u16.  Lossy if underlying iterator yields i16,
- `fn into_i16(self: Self) -> rotations::CastingIter<'a, rotations::I16>` - Reinterpret rotations as u16.  Lossy if underlying iterator yields u16
- `fn into_u16(self: Self) -> rotations::CastingIter<'a, rotations::U16>` - Reinterpret rotations as u16.  Lossy if underlying iterator yields f32.
- `fn into_f32(self: Self) -> rotations::CastingIter<'a, rotations::F32>` - Reinterpret rotations as f32.  Lossy if underlying iterator yields i16

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::animation::util::Scales

*Type Alias*: `accessor::Iter<'a, [f32; 3]>`

Animation output sampler values of type `[f32; 3]`.



## gltf::animation::util::Translations

*Type Alias*: `accessor::Iter<'a, [f32; 3]>`

Animation output sampler values of type `[f32; 3]`.



## Module: morph_target_weights

Casting iterator adapters for morph target weights.



## Module: rotations

Casting iterator adapters for rotations.



