**itertools > powerset**

# Module: powerset

## Contents

**Structs**

- [`Powerset`](#powerset) - An iterator to iterate through the powerset of the elements from an iterator.

---

## itertools::powerset::Powerset

*Struct*

An iterator to iterate through the powerset of the elements from an iterator.

See [`.powerset()`](crate::Itertools::powerset) for more
information.

**Generic Parameters:**
- I

**Traits:** FusedIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut ::std::fmt::Formatter) -> ::std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`



