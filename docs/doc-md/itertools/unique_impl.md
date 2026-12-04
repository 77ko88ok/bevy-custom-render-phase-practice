**itertools > unique_impl**

# Module: unique_impl

## Contents

**Structs**

- [`Unique`](#unique) - An iterator adapter to filter out duplicate elements.
- [`UniqueBy`](#uniqueby) - An iterator adapter to filter out duplicate elements.

---

## itertools::unique_impl::Unique

*Struct*

An iterator adapter to filter out duplicate elements.

See [`.unique()`](crate::Itertools::unique) for more information.

**Generic Parameters:**
- I

**Traits:** FusedIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut ::std::fmt::Formatter) -> ::std::fmt::Result`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`



## itertools::unique_impl::UniqueBy

*Struct*

An iterator adapter to filter out duplicate elements.

See [`.unique_by()`](crate::Itertools::unique) for more information.

**Generic Parameters:**
- I
- V
- F

**Traits:** FusedIterator

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
- **Debug**
  - `fn fmt(self: &Self, f: & mut ::std::fmt::Formatter) -> ::std::fmt::Result`



