**itertools > combinations_with_replacement**

# Module: combinations_with_replacement

## Contents

**Structs**

- [`CombinationsWithReplacement`](#combinationswithreplacement) - An iterator to iterate through all the `n`-length combinations in an iterator, with replacement.

---

## itertools::combinations_with_replacement::CombinationsWithReplacement

*Struct*

An iterator to iterate through all the `n`-length combinations in an iterator, with replacement.

See [`.combinations_with_replacement()`](crate::Itertools::combinations_with_replacement)
for more information.

**Generic Parameters:**
- I

**Traits:** FusedIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut ::std::fmt::Formatter) -> ::std::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
- **Clone**
  - `fn clone(self: &Self) -> Self`



