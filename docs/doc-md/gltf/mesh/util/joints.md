**gltf > mesh > util > joints**

# Module: mesh::util::joints

## Contents

**Structs**

- [`CastingIter`](#castingiter) - Casting iterator for `Joints`.
- [`U16`](#u16) - Type which describes how to cast any joint into u16.

**Traits**

- [`Cast`](#cast) - Trait for types which describe casting behaviour.

---

## gltf::mesh::util::joints::Cast

*Trait*

Trait for types which describe casting behaviour.

**Methods:**

- `Output`: Output type.
- `cast_u8`: Cast from u8.
- `cast_u16`: Cast from u16.



## gltf::mesh::util::joints::CastingIter

*Struct*

Casting iterator for `Joints`.

**Generic Parameters:**
- 'a
- T

**Tuple Struct**: `()`

**Methods:**

- `fn unwrap(self: Self) -> ReadJoints<'a>` - Unwrap underlying `Joints` object.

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



## gltf::mesh::util::joints::U16

*Struct*

Type which describes how to cast any joint into u16.

**Unit Struct**

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Cast**
  - `fn cast_u8(x: [u8; 4]) -> <Self as >::Output`
  - `fn cast_u16(x: [u16; 4]) -> <Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



