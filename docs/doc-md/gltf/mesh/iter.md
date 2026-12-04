**gltf > mesh > iter**

# Module: mesh::iter

## Contents

**Structs**

- [`Attributes`](#attributes) - An `Iterator` that visits the attributes of a `Primitive`.
- [`MorphTargets`](#morphtargets) - An `Iterator` that visits the morph targets of a `Primitive`.
- [`Primitives`](#primitives) - An `Iterator` that visits the primitives of a `Mesh`.

---

## gltf::mesh::iter::Attributes

*Struct*

An `Iterator` that visits the attributes of a `Primitive`.

**Generic Parameters:**
- 'a

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## gltf::mesh::iter::MorphTargets

*Struct*

An `Iterator` that visits the morph targets of a `Primitive`.

**Generic Parameters:**
- 'a

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`



## gltf::mesh::iter::Primitives

*Struct*

An `Iterator` that visits the primitives of a `Mesh`.

**Generic Parameters:**
- 'a

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



