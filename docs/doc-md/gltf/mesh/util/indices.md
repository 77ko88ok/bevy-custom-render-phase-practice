**gltf > mesh > util > indices**

# Module: mesh::util::indices

## Contents

**Structs**

- [`CastingIter`](#castingiter) - Casting iterator for `Indices`.
- [`U32`](#u32) - Type which describes how to cast any index into u32.

**Traits**

- [`Cast`](#cast) - Trait for types which describe casting behaviour.

---

## gltf::mesh::util::indices::Cast

*Trait*

Trait for types which describe casting behaviour.

**Methods:**

- `Output`: Output type.
- `cast_u8`: Cast from u8.
- `cast_u16`: Cast from u16.
- `cast_u32`: Cast from u32.



## gltf::mesh::util::indices::CastingIter

*Struct*

Casting iterator for `Indices`.

**Generic Parameters:**
- 'a
- T

**Tuple Struct**: `()`

**Methods:**

- `fn unwrap(self: Self) -> ReadIndices<'a>` - Unwrap underlying `Indices` object.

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



## gltf::mesh::util::indices::U32

*Struct*

Type which describes how to cast any index into u32.

**Unit Struct**

**Trait Implementations:**

- **Cast**
  - `fn cast_u8(x: u8) -> <Self as >::Output`
  - `fn cast_u16(x: u16) -> <Self as >::Output`
  - `fn cast_u32(x: u32) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



