**gltf > mesh > util > tex_coords**

# Module: mesh::util::tex_coords

## Contents

**Structs**

- [`CastingIter`](#castingiter) - Casting iterator for `TexCoords`.
- [`F32`](#f32) - Type which describes how to cast any texture coordinate into pair of f32.
- [`U16`](#u16) - Type which describes how to cast any texture coordinate into pair of u16.
- [`U8`](#u8) - Type which describes how to cast any texture coordinate into pair of u8.

**Traits**

- [`Cast`](#cast) - Trait for types which describe casting behaviour.

---

## gltf::mesh::util::tex_coords::Cast

*Trait*

Trait for types which describe casting behaviour.

**Methods:**

- `Output`: Output type.
- `cast_u8`: Cast from u8 pair.
- `cast_u16`: Cast from u16 pair.
- `cast_f32`: Cast from f32 pair.



## gltf::mesh::util::tex_coords::CastingIter

*Struct*

Casting iterator for `TexCoords`.

**Generic Parameters:**
- 'a
- T

**Tuple Struct**: `()`

**Methods:**

- `fn unwrap(self: Self) -> ReadTexCoords<'a>` - Unwrap underlying `TexCoords` object.

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth(self: & mut Self, x: usize) -> Option<<Self as >::Item>`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn count(self: Self) -> usize`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::mesh::util::tex_coords::F32

*Struct*

Type which describes how to cast any texture coordinate into pair of f32.

**Unit Struct**

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Cast**
  - `fn cast_u8(x: [u8; 2]) -> <Self as >::Output`
  - `fn cast_u16(x: [u16; 2]) -> <Self as >::Output`
  - `fn cast_f32(x: [f32; 2]) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## gltf::mesh::util::tex_coords::U16

*Struct*

Type which describes how to cast any texture coordinate into pair of u16.

**Unit Struct**

**Trait Implementations:**

- **Cast**
  - `fn cast_u8(x: [u8; 2]) -> <Self as >::Output`
  - `fn cast_u16(x: [u16; 2]) -> <Self as >::Output`
  - `fn cast_f32(x: [f32; 2]) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::mesh::util::tex_coords::U8

*Struct*

Type which describes how to cast any texture coordinate into pair of u8.

**Unit Struct**

**Trait Implementations:**

- **Cast**
  - `fn cast_u8(x: [u8; 2]) -> <Self as >::Output`
  - `fn cast_u16(x: [u16; 2]) -> <Self as >::Output`
  - `fn cast_f32(x: [f32; 2]) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



