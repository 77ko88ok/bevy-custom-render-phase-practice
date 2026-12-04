**gltf > mesh > util > colors**

# Module: mesh::util::colors

## Contents

**Structs**

- [`CastingIter`](#castingiter) - Casting iterator for `Colors`.
- [`RgbF32`](#rgbf32) - Type which describes how to cast any color into RGB f32.
- [`RgbU16`](#rgbu16) - Type which describes how to cast any color into RGB u16.
- [`RgbU8`](#rgbu8) - Type which describes how to cast any color into RGB u8.
- [`RgbaF32`](#rgbaf32) - Type which describes how to cast any color into RGBA f32.
- [`RgbaU16`](#rgbau16) - Type which describes how to cast any color into RGBA u16.
- [`RgbaU8`](#rgbau8) - Type which describes how to cast any color into RGBA u8.

**Traits**

- [`Cast`](#cast) - Trait for types which describe casting behaviour.

---

## gltf::mesh::util::colors::Cast

*Trait*

Trait for types which describe casting behaviour.

**Methods:**

- `Output`: Output type.
- `cast_rgb_u8`: Cast from RGB u8.
- `cast_rgb_u16`: Cast from RGB u16.
- `cast_rgb_f32`: Cast from RGB f32.
- `cast_rgba_u8`: Cast from RGBA u8.
- `cast_rgba_u16`: Cast from RGBA u16.
- `cast_rgba_f32`: Cast from RGBA f32.



## gltf::mesh::util::colors::CastingIter

*Struct*

Casting iterator for `Colors`.

**Generic Parameters:**
- 'a
- T

**Tuple Struct**: `()`

**Methods:**

- `fn unwrap(self: Self) -> ReadColors<'a>` - Unwrap underlying `ReadColors` object.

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



## gltf::mesh::util::colors::RgbF32

*Struct*

Type which describes how to cast any color into RGB f32.

**Unit Struct**

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Cast**
  - `fn cast_rgb_u8(x: [u8; 3]) -> <Self as >::Output`
  - `fn cast_rgb_u16(x: [u16; 3]) -> <Self as >::Output`
  - `fn cast_rgb_f32(x: [f32; 3]) -> <Self as >::Output`
  - `fn cast_rgba_u8(x: [u8; 4]) -> <Self as >::Output`
  - `fn cast_rgba_u16(x: [u16; 4]) -> <Self as >::Output`
  - `fn cast_rgba_f32(x: [f32; 4]) -> <Self as >::Output`



## gltf::mesh::util::colors::RgbU16

*Struct*

Type which describes how to cast any color into RGB u16.

**Unit Struct**

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Cast**
  - `fn cast_rgb_u8(x: [u8; 3]) -> <Self as >::Output`
  - `fn cast_rgb_u16(x: [u16; 3]) -> <Self as >::Output`
  - `fn cast_rgb_f32(x: [f32; 3]) -> <Self as >::Output`
  - `fn cast_rgba_u8(x: [u8; 4]) -> <Self as >::Output`
  - `fn cast_rgba_u16(x: [u16; 4]) -> <Self as >::Output`
  - `fn cast_rgba_f32(x: [f32; 4]) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## gltf::mesh::util::colors::RgbU8

*Struct*

Type which describes how to cast any color into RGB u8.

**Unit Struct**

**Trait Implementations:**

- **Cast**
  - `fn cast_rgb_u8(x: [u8; 3]) -> <Self as >::Output`
  - `fn cast_rgb_u16(x: [u16; 3]) -> <Self as >::Output`
  - `fn cast_rgb_f32(x: [f32; 3]) -> <Self as >::Output`
  - `fn cast_rgba_u8(x: [u8; 4]) -> <Self as >::Output`
  - `fn cast_rgba_u16(x: [u16; 4]) -> <Self as >::Output`
  - `fn cast_rgba_f32(x: [f32; 4]) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::mesh::util::colors::RgbaF32

*Struct*

Type which describes how to cast any color into RGBA f32.

**Unit Struct**

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Cast**
  - `fn cast_rgb_u8(x: [u8; 3]) -> <Self as >::Output`
  - `fn cast_rgb_u16(x: [u16; 3]) -> <Self as >::Output`
  - `fn cast_rgb_f32(x: [f32; 3]) -> <Self as >::Output`
  - `fn cast_rgba_u8(x: [u8; 4]) -> <Self as >::Output`
  - `fn cast_rgba_u16(x: [u16; 4]) -> <Self as >::Output`
  - `fn cast_rgba_f32(x: [f32; 4]) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## gltf::mesh::util::colors::RgbaU16

*Struct*

Type which describes how to cast any color into RGBA u16.

**Unit Struct**

**Trait Implementations:**

- **Cast**
  - `fn cast_rgb_u8(x: [u8; 3]) -> <Self as >::Output`
  - `fn cast_rgb_u16(x: [u16; 3]) -> <Self as >::Output`
  - `fn cast_rgb_f32(x: [f32; 3]) -> <Self as >::Output`
  - `fn cast_rgba_u8(x: [u8; 4]) -> <Self as >::Output`
  - `fn cast_rgba_u16(x: [u16; 4]) -> <Self as >::Output`
  - `fn cast_rgba_f32(x: [f32; 4]) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::mesh::util::colors::RgbaU8

*Struct*

Type which describes how to cast any color into RGBA u8.

**Unit Struct**

**Trait Implementations:**

- **Cast**
  - `fn cast_rgb_u8(x: [u8; 3]) -> <Self as >::Output`
  - `fn cast_rgb_u16(x: [u16; 3]) -> <Self as >::Output`
  - `fn cast_rgb_f32(x: [f32; 3]) -> <Self as >::Output`
  - `fn cast_rgba_u8(x: [u8; 4]) -> <Self as >::Output`
  - `fn cast_rgba_u16(x: [u16; 4]) -> <Self as >::Output`
  - `fn cast_rgba_f32(x: [f32; 4]) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



