**gltf > animation > util > morph_target_weights**

# Module: animation::util::morph_target_weights

## Contents

**Structs**

- [`CastingIter`](#castingiter) - Casting iterator for `MorphTargetWeights`.
- [`F32`](#f32) - Type which describes how to cast any weight into f32.
- [`I16`](#i16) - Type which describes how to cast any weight into i16.
- [`I8`](#i8) - Type which describes how to cast any weight into i8.
- [`U16`](#u16) - Type which describes how to cast any weight into u16.
- [`U8`](#u8) - Type which describes how to cast any weight into u8.

**Traits**

- [`Cast`](#cast) - Trait for types which describe casting behaviour.

---

## gltf::animation::util::morph_target_weights::Cast

*Trait*

Trait for types which describe casting behaviour.

**Methods:**

- `Output`: Output type.
- `cast_i8`: Cast from i8.
- `cast_u8`: Cast from u8.
- `cast_i16`: Cast from i16.
- `cast_u16`: Cast from u16.
- `cast_f32`: Cast from f32.



## gltf::animation::util::morph_target_weights::CastingIter

*Struct*

Casting iterator for `MorphTargetWeights`.

**Generic Parameters:**
- 'a
- T

**Tuple Struct**: `()`

**Methods:**

- `fn unwrap(self: Self) -> MorphTargetWeights<'a>` - Unwrap underlying `MorphTargetWeights` object.

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth(self: & mut Self, x: usize) -> Option<<Self as >::Item>`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn count(self: Self) -> usize`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## gltf::animation::util::morph_target_weights::F32

*Struct*

Type which describes how to cast any weight into f32.

**Unit Struct**

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Cast**
  - `fn cast_i8(x: i8) -> <Self as >::Output`
  - `fn cast_u8(x: u8) -> <Self as >::Output`
  - `fn cast_i16(x: i16) -> <Self as >::Output`
  - `fn cast_u16(x: u16) -> <Self as >::Output`
  - `fn cast_f32(x: f32) -> <Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::animation::util::morph_target_weights::I16

*Struct*

Type which describes how to cast any weight into i16.

**Unit Struct**

**Trait Implementations:**

- **Cast**
  - `fn cast_i8(x: i8) -> <Self as >::Output`
  - `fn cast_u8(x: u8) -> <Self as >::Output`
  - `fn cast_i16(x: i16) -> <Self as >::Output`
  - `fn cast_u16(x: u16) -> <Self as >::Output`
  - `fn cast_f32(x: f32) -> <Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## gltf::animation::util::morph_target_weights::I8

*Struct*

Type which describes how to cast any weight into i8.

**Unit Struct**

**Trait Implementations:**

- **Cast**
  - `fn cast_i8(x: i8) -> <Self as >::Output`
  - `fn cast_u8(x: u8) -> <Self as >::Output`
  - `fn cast_i16(x: i16) -> <Self as >::Output`
  - `fn cast_u16(x: u16) -> <Self as >::Output`
  - `fn cast_f32(x: f32) -> <Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## gltf::animation::util::morph_target_weights::U16

*Struct*

Type which describes how to cast any weight into u16.

**Unit Struct**

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Cast**
  - `fn cast_i8(x: i8) -> <Self as >::Output`
  - `fn cast_u8(x: u8) -> <Self as >::Output`
  - `fn cast_i16(x: i16) -> <Self as >::Output`
  - `fn cast_u16(x: u16) -> <Self as >::Output`
  - `fn cast_f32(x: f32) -> <Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::animation::util::morph_target_weights::U8

*Struct*

Type which describes how to cast any weight into u8.

**Unit Struct**

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Cast**
  - `fn cast_i8(x: i8) -> <Self as >::Output`
  - `fn cast_u8(x: u8) -> <Self as >::Output`
  - `fn cast_i16(x: i16) -> <Self as >::Output`
  - `fn cast_u16(x: u16) -> <Self as >::Output`
  - `fn cast_f32(x: f32) -> <Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



