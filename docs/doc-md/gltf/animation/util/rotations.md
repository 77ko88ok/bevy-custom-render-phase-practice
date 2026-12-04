**gltf > animation > util > rotations**

# Module: animation::util::rotations

## Contents

**Structs**

- [`CastingIter`](#castingiter) - Casting iterator for `Rotations`.
- [`F32`](#f32) - Type which describes how to cast any weight into f32.
- [`I16`](#i16) - Type which describes how to cast any weight into i16.
- [`I8`](#i8) - Type which describes how to cast any weight into i8.
- [`U16`](#u16) - Type which describes how to cast any weight into u16.
- [`U8`](#u8) - Type which describes how to cast any weight into u8.

**Traits**

- [`Cast`](#cast) - Trait for types which describe casting behaviour.

---

## gltf::animation::util::rotations::Cast

*Trait*

Trait for types which describe casting behaviour.

**Methods:**

- `Output`: Output type.
- `cast_i8`: Cast from i8.
- `cast_u8`: Cast from u8.
- `cast_i16`: Cast from i16.
- `cast_u16`: Cast from u16.
- `cast_f32`: Cast from f32.



## gltf::animation::util::rotations::CastingIter

*Struct*

Casting iterator for `Rotations`.

**Generic Parameters:**
- 'a
- T

**Tuple Struct**: `()`

**Methods:**

- `fn unwrap(self: Self) -> Rotations<'a>` - Unwrap underlying `Rotations` object.

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth(self: & mut Self, x: usize) -> Option<<Self as >::Item>`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn count(self: Self) -> usize`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## gltf::animation::util::rotations::F32

*Struct*

Type which describes how to cast any weight into f32.

**Unit Struct**

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Cast**
  - `fn cast_i8(x: [i8; 4]) -> <Self as >::Output`
  - `fn cast_u8(x: [u8; 4]) -> <Self as >::Output`
  - `fn cast_i16(x: [i16; 4]) -> <Self as >::Output`
  - `fn cast_u16(x: [u16; 4]) -> <Self as >::Output`
  - `fn cast_f32(x: [f32; 4]) -> <Self as >::Output`



## gltf::animation::util::rotations::I16

*Struct*

Type which describes how to cast any weight into i16.

**Unit Struct**

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Cast**
  - `fn cast_i8(x: [i8; 4]) -> <Self as >::Output`
  - `fn cast_u8(x: [u8; 4]) -> <Self as >::Output`
  - `fn cast_i16(x: [i16; 4]) -> <Self as >::Output`
  - `fn cast_u16(x: [u16; 4]) -> <Self as >::Output`
  - `fn cast_f32(x: [f32; 4]) -> <Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::animation::util::rotations::I8

*Struct*

Type which describes how to cast any weight into i8.

**Unit Struct**

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Cast**
  - `fn cast_i8(x: [i8; 4]) -> <Self as >::Output`
  - `fn cast_u8(x: [u8; 4]) -> <Self as >::Output`
  - `fn cast_i16(x: [i16; 4]) -> <Self as >::Output`
  - `fn cast_u16(x: [u16; 4]) -> <Self as >::Output`
  - `fn cast_f32(x: [f32; 4]) -> <Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::animation::util::rotations::U16

*Struct*

Type which describes how to cast any weight into u16.

**Unit Struct**

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Cast**
  - `fn cast_i8(x: [i8; 4]) -> <Self as >::Output`
  - `fn cast_u8(x: [u8; 4]) -> <Self as >::Output`
  - `fn cast_i16(x: [i16; 4]) -> <Self as >::Output`
  - `fn cast_u16(x: [u16; 4]) -> <Self as >::Output`
  - `fn cast_f32(x: [f32; 4]) -> <Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::animation::util::rotations::U8

*Struct*

Type which describes how to cast any weight into u8.

**Unit Struct**

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



