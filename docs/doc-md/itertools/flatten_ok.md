**itertools > flatten_ok**

# Module: flatten_ok

## Contents

**Structs**

- [`FlattenOk`](#flattenok) - An iterator adaptor that flattens `Result::Ok` values and

---

## itertools::flatten_ok::FlattenOk

*Struct*

An iterator adaptor that flattens `Result::Ok` values and
allows `Result::Err` values through unchanged.

See [`.flatten_ok()`](crate::Itertools::flatten_ok) for more information.

**Generic Parameters:**
- I
- T
- E

**Traits:** FusedIterator

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn rfold<B, F>(self: Self, init: B, f: F) -> B`
- **Debug**
  - `fn fmt(self: &Self, f: & mut ::std::fmt::Formatter) -> ::std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



