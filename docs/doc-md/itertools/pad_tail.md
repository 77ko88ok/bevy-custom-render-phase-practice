**itertools > pad_tail**

# Module: pad_tail

## Contents

**Structs**

- [`PadUsing`](#padusing) - An iterator adaptor that pads a sequence to a minimum length by filling

---

## itertools::pad_tail::PadUsing

*Struct*

An iterator adaptor that pads a sequence to a minimum length by filling
missing elements using a closure.

Iterator element type is `I::Item`.

See [`.pad_using()`](crate::Itertools::pad_using) for more information.

**Generic Parameters:**
- I
- F

**Traits:** ExactSizeIterator, FusedIterator

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, G>(self: Self, init: B, f: G) -> B`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn rfold<B, G>(self: Self, init: B, f: G) -> B`
- **Debug**
  - `fn fmt(self: &Self, f: & mut ::std::fmt::Formatter) -> ::std::fmt::Result`



