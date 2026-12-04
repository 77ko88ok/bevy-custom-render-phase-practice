**tinyvec > arrayvec_drain**

# Module: arrayvec_drain

## Contents

**Structs**

- [`ArrayVecDrain`](#arrayvecdrain) - Draining iterator for [`ArrayVec`]

---

## tinyvec::arrayvec_drain::ArrayVecDrain

*Struct*

Draining iterator for [`ArrayVec`]

See [`ArrayVec::drain`](ArrayVec::drain)

**Generic Parameters:**
- 'a
- T

**Traits:** FusedIterator, ExactSizeIterator

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth_back(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn for_each<F>(self: Self, f: F)`



