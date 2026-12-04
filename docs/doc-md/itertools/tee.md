**itertools > tee**

# Module: tee

## Contents

**Structs**

- [`Tee`](#tee) - One half of an iterator pair where both return the same elements.

---

## itertools::tee::Tee

*Struct*

One half of an iterator pair where both return the same elements.

See [`.tee()`](crate::Itertools::tee) for more information.

**Generic Parameters:**
- I

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



