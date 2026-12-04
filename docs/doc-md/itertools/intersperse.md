**itertools > intersperse**

# Module: intersperse

## Contents

**Structs**

- [`IntersperseElementSimple`](#intersperseelementsimple)
- [`IntersperseWith`](#interspersewith) - An iterator adaptor to insert a particular value created by a function

**Traits**

- [`IntersperseElement`](#intersperseelement)

**Type Aliases**

- [`Intersperse`](#intersperse) - An iterator adaptor to insert a particular value

---

## itertools::intersperse::Intersperse

*Type Alias*: `IntersperseWith<I, IntersperseElementSimple<<I as Iterator>::Item>>`

An iterator adaptor to insert a particular value
between each element of the adapted iterator.

Iterator element type is `I::Item`

This iterator is *fused*.

See [`.intersperse()`](crate::Itertools::intersperse) for more information.



## itertools::intersperse::IntersperseElement

*Trait*

**Methods:**

- `generate`



## itertools::intersperse::IntersperseElementSimple

*Struct*

**Generic Parameters:**
- Item

**Tuple Struct**: `()`



## itertools::intersperse::IntersperseWith

*Struct*

An iterator adaptor to insert a particular value created by a function
between each element of the adapted iterator.

Iterator element type is `I::Item`

This iterator is *fused*.

See [`.intersperse_with()`](crate::Itertools::intersperse_with) for more information.

**Generic Parameters:**
- I
- ElemF

**Traits:** FusedIterator

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



