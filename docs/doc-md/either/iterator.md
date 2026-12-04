**either > iterator**

# Module: iterator

## Contents

**Structs**

- [`IterEither`](#itereither) - Iterator that maps left or right iterators to corresponding `Either`-wrapped items.

---

## either::iterator::IterEither

*Struct*

Iterator that maps left or right iterators to corresponding `Either`-wrapped items.

This struct is created by the [`Either::factor_into_iter`],
[`factor_iter`][Either::factor_iter],
and [`factor_iter_mut`][Either::factor_iter_mut] methods.

**Generic Parameters:**
- L
- R

**Traits:** FusedIterator

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth_back(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
  - `fn rfold<Acc, G>(self: Self, init: Acc, f: G) -> Acc`
  - `fn rfind<P>(self: & mut Self, predicate: P) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<Acc, G>(self: Self, init: Acc, f: G) -> Acc`
  - `fn for_each<F>(self: Self, f: F)`
  - `fn count(self: Self) -> usize`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
  - `fn collect<B>(self: Self) -> B`
  - `fn partition<B, F>(self: Self, f: F) -> (B, B)`
  - `fn all<F>(self: & mut Self, f: F) -> bool`
  - `fn any<F>(self: & mut Self, f: F) -> bool`
  - `fn find<P>(self: & mut Self, predicate: P) -> Option<<Self as >::Item>`
  - `fn find_map<B, F>(self: & mut Self, f: F) -> Option<B>`
  - `fn position<P>(self: & mut Self, predicate: P) -> Option<usize>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`



