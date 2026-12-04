**itertools > permutations**

# Module: permutations

## Contents

**Structs**

- [`Permutations`](#permutations) - An iterator adaptor that iterates through all the `k`-permutations of the

---

## itertools::permutations::Permutations

*Struct*

An iterator adaptor that iterates through all the `k`-permutations of the
elements from an iterator.

See [`.permutations()`](crate::Itertools::permutations) for
more information.

**Generic Parameters:**
- I

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn count(self: Self) -> usize`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut ::std::fmt::Formatter) -> ::std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



