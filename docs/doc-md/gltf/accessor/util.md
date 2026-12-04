**gltf > accessor > util**

# Module: accessor::util

## Contents

**Structs**

- [`ItemIter`](#itemiter) - Visits the items in an [`Accessor`].
- [`SparseIter`](#sparseiter) - Iterates over a sparse accessor.

**Enums**

- [`Iter`](#iter) - General iterator for an accessor.
- [`SparseIndicesIter`](#sparseindicesiter) - Iterator over indices of sparse accessor.

**Traits**

- [`Item`](#item) - Represents items that can be read by an [`Accessor`].

---

## gltf::accessor::util::Item

*Trait*

Represents items that can be read by an [`Accessor`].

[`Accessor`]: struct.Accessor.html

**Methods:**

- `from_slice`: Create an object of this type from a byte slice.
- `zero`: Create an object of this type that represents a zero value.



## gltf::accessor::util::ItemIter

*Struct*

Visits the items in an [`Accessor`].

[`Accessor`]: struct.Accessor.html

**Generic Parameters:**
- 'a
- T

**Methods:**

- `fn new(slice: &'a [u8], stride: usize) -> Self` - Constructor.

**Traits:** ExactSizeIterator, Copy

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth(self: & mut Self, nth: usize) -> Option<<Self as >::Item>`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn count(self: Self) -> usize`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::accessor::util::Iter

*Enum*

General iterator for an accessor.

**Generic Parameters:**
- 'a
- T

**Variants:**
- `Standard(ItemIter<'a, T>)` - Standard accessor iterator.
- `Sparse(SparseIter<'a, T>)` - Iterator for accessor with sparse values.

**Methods:**

- `fn new<F>(accessor: super::Accessor<'a>, get_buffer_data: F) -> Option<Iter<'s, T>>` - Constructor.

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth(self: & mut Self, nth: usize) -> Option<<Self as >::Item>`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn count(self: Self) -> usize`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## gltf::accessor::util::SparseIndicesIter

*Enum*

Iterator over indices of sparse accessor.

**Generic Parameters:**
- 'a

**Variants:**
- `U8(ItemIter<'a, u8>)` - 8-bit indices.
- `U16(ItemIter<'a, u16>)` - 16-bit indices.
- `U32(ItemIter<'a, u32>)` - 32-bit indices.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## gltf::accessor::util::SparseIter

*Struct*

Iterates over a sparse accessor.

**Generic Parameters:**
- 'a
- T

**Methods:**

- `fn new(base: Option<ItemIter<'a, T>>, indices: SparseIndicesIter<'a>, values: ItemIter<'a, T>) -> Self` - Constructor.
- `fn with_base_count(base: Option<ItemIter<'a, T>>, base_count: usize, indices: SparseIndicesIter<'a>, values: ItemIter<'a, T>) -> Self` - Supplemental constructor.

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



