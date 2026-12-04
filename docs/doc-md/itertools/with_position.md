**itertools > with_position**

# Module: with_position

## Contents

**Structs**

- [`WithPosition`](#withposition) - An iterator adaptor that wraps each element in an [`Position`].

**Enums**

- [`Position`](#position) - The first component of the value yielded by `WithPosition`.

---

## itertools::with_position::Position

*Enum*

The first component of the value yielded by `WithPosition`.
Indicates the position of this element in the iterator results.

See [`.with_position()`](crate::Itertools::with_position) for more information.

**Variants:**
- `First` - This is the first element.
- `Middle` - This is neither the first nor the last element.
- `Last` - This is the last element.
- `Only` - This is the only element.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## itertools::with_position::WithPosition

*Struct*

An iterator adaptor that wraps each element in an [`Position`].

Iterator element type is `(Position, I::Item)`.

See [`.with_position()`](crate::Itertools::with_position) for more information.

**Generic Parameters:**
- I

**Traits:** ExactSizeIterator, FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut ::std::fmt::Formatter) -> ::std::fmt::Result`



