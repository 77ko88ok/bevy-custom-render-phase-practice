**zerovec > varzerovec > components**

# Module: varzerovec::components

## Contents

**Structs**

- [`Index16`](#index16) - This is a [`VarZeroVecFormat`] that stores u16s in the index array, and a u16 for a length.
- [`Index32`](#index32) - This is a [`VarZeroVecFormat`] that stores u32s in the index array, and a u32 for a length.
- [`Index8`](#index8) - This is a [`VarZeroVecFormat`] that stores u8s in the index array, and a u8 for a length.
- [`VarZeroSliceIter`](#varzerosliceiter) - An iterator over [`VarZeroSlice`](super::VarZeroSlice)
- [`VarZeroVecComponents`](#varzeroveccomponents) - A more parsed version of [`VarZeroSlice`](super::VarZeroSlice). This type is where most of the[ `VarZeroVec`](super::VarZeroVec)

**Traits**

- [`VarZeroVecFormat`](#varzerovecformat) - This trait allows switching between different possible internal

---

## zerovec::varzerovec::components::Index16

*Struct*

This is a [`VarZeroVecFormat`] that stores u16s in the index array, and a u16 for a length.

Will have a smaller data size, but it's more likely for larger arrays
to be unrepresentable (and error on construction)

This is the default index size used by all [`VarZeroVec`](super::VarZeroVec) types.

**Unit Struct**

**Traits:** Copy, VarZeroVecFormat, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## zerovec::varzerovec::components::Index32

*Struct*

This is a [`VarZeroVecFormat`] that stores u32s in the index array, and a u32 for a length.
Will have a larger data size, but will support large arrays without
problems.

**Unit Struct**

**Traits:** Eq, VarZeroVecFormat, Copy

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## zerovec::varzerovec::components::Index8

*Struct*

This is a [`VarZeroVecFormat`] that stores u8s in the index array, and a u8 for a length.

Will have a smaller data size, but it's *extremely* likely for larger arrays
to be unrepresentable (and error on construction). Should probably be used
for known-small arrays, where all but the last field are known-small.

**Unit Struct**

**Traits:** VarZeroVecFormat, Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## zerovec::varzerovec::components::VarZeroSliceIter

*Struct*

An iterator over [`VarZeroSlice`](super::VarZeroSlice)

**Generic Parameters:**
- 'a
- T
- F

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## zerovec::varzerovec::components::VarZeroVecComponents

*Struct*

A more parsed version of [`VarZeroSlice`](super::VarZeroSlice). This type is where most of the[ `VarZeroVec`](super::VarZeroVec)
internal representation code lies.

This is *basically* an `&'a [u8]` to a zero copy buffer, but split out into
the buffer components. Logically this is capable of behaving as
a `&'a [T::VarULE]`, but since `T::VarULE` is unsized that type does not actually
exist.

See [`VarZeroVecComponents::parse_bytes()`] for information on the internal invariants involved

**Generic Parameters:**
- 'a
- T
- F



## zerovec::varzerovec::components::VarZeroVecFormat

*Trait*

This trait allows switching between different possible internal
representations of [`VarZeroVec`](super::VarZeroVec).

Currently this crate supports three formats: [`Index8`], [`Index16`] and [`Index32`],
with [`Index16`] being the default for all [`VarZeroVec`](super::VarZeroVec)
types unless explicitly specified otherwise.

Do not implement this trait, its internals may be changed in the future,
and all of its associated items are hidden from the docs.



