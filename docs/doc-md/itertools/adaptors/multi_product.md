**itertools > adaptors > multi_product**

# Module: adaptors::multi_product

## Contents

**Structs**

- [`MultiProduct`](#multiproduct) - An iterator adaptor that iterates over the cartesian product of

---

## itertools::adaptors::multi_product::MultiProduct

*Struct*

An iterator adaptor that iterates over the cartesian product of
multiple iterators of type `I`.

An iterator element type is `Vec<I::Item>`.

See [`.multi_cartesian_product()`](crate::Itertools::multi_cartesian_product)
for more information.

**Generic Parameters:**
- I

**Tuple Struct**: `()`

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn count(self: Self) -> usize`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut ::std::fmt::Formatter) -> ::std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



