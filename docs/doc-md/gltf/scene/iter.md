**gltf > scene > iter**

# Module: scene::iter

## Contents

**Structs**

- [`Children`](#children) - An `Iterator` that visits the children of a node.
- [`Nodes`](#nodes) - An `Iterator` that visits the nodes in a scene.

---

## gltf::scene::iter::Children

*Struct*

An `Iterator` that visits the children of a node.

**Generic Parameters:**
- 'a

**Traits:** ExactSizeIterator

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



## gltf::scene::iter::Nodes

*Struct*

An `Iterator` that visits the nodes in a scene.

**Generic Parameters:**
- 'a

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



