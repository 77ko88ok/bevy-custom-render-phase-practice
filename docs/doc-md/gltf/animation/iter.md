**gltf > animation > iter**

# Module: animation::iter

## Contents

**Structs**

- [`Channels`](#channels) - An `Iterator` that visits the channels of an animation.
- [`Samplers`](#samplers) - An `Iterator` that visits the samplers of an animation.

---

## gltf::animation::iter::Channels

*Struct*

An `Iterator` that visits the channels of an animation.

**Generic Parameters:**
- 'a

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



## gltf::animation::iter::Samplers

*Struct*

An `Iterator` that visits the samplers of an animation.

**Generic Parameters:**
- 'a

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



