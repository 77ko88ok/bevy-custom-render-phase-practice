**itertools > zip_longest**

# Module: zip_longest

## Contents

**Structs**

- [`ZipLongest`](#ziplongest) - An iterator which iterates two other iterators simultaneously

---

## itertools::zip_longest::ZipLongest

*Struct*

An iterator which iterates two other iterators simultaneously
and wraps the elements in [`EitherOrBoth`].

This iterator is *fused*.

See [`.zip_longest()`](crate::Itertools::zip_longest) for more information.

**Generic Parameters:**
- T
- U

**Traits:** ExactSizeIterator, FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn rfold<B, F>(self: Self, init: B, f: F) -> B`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



