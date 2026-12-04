**itertools > take_while_inclusive**

# Module: take_while_inclusive

## Contents

**Structs**

- [`TakeWhileInclusive`](#takewhileinclusive) - An iterator adaptor that consumes elements while the given predicate is

---

## itertools::take_while_inclusive::TakeWhileInclusive

*Struct*

An iterator adaptor that consumes elements while the given predicate is
`true`, including the element for which the predicate first returned
`false`.

See [`.take_while_inclusive()`](crate::Itertools::take_while_inclusive)
for more information.

**Generic Parameters:**
- I
- F

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, Fold>(self: Self, init: B, f: Fold) -> B`
- **Debug**
  - `fn fmt(self: &Self, f: & mut ::std::fmt::Formatter) -> ::std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



