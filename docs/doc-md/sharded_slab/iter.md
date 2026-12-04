**sharded_slab > iter**

# Module: iter

## Contents

**Structs**

- [`UniqueIter`](#uniqueiter) - An exclusive fused iterator over the items in a [`Slab`](crate::Slab).

---

## sharded_slab::iter::UniqueIter

*Struct*

An exclusive fused iterator over the items in a [`Slab`](crate::Slab).

**Generic Parameters:**
- 'a
- T
- C

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



