**itertools > peeking_take_while**

# Module: peeking_take_while

## Contents

**Structs**

- [`PeekingTakeWhile`](#peekingtakewhile) - An iterator adaptor that takes items while a closure returns `true`.

**Traits**

- [`PeekingNext`](#peekingnext) - An iterator that allows peeking at an element before deciding to accept it.

---

## itertools::peeking_take_while::PeekingNext

*Trait*

An iterator that allows peeking at an element before deciding to accept it.

See [`.peeking_take_while()`](crate::Itertools::peeking_take_while)
for more information.

This is implemented by peeking adaptors like peekable and put back,
but also by a few iterators that can be peeked natively, like the slice’s
by reference iterator ([`std::slice::Iter`]).

**Methods:**

- `peeking_next`: Pass a reference to the next iterator element to the closure `accept`;



## itertools::peeking_take_while::PeekingTakeWhile

*Struct*

An iterator adaptor that takes items while a closure returns `true`.

See [`.peeking_take_while()`](crate::Itertools::peeking_take_while)
for more information.

**Generic Parameters:**
- 'a
- I
- F

**Trait Implementations:**

- **PeekingNext**
  - `fn peeking_next<G>(self: & mut Self, g: G) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut ::std::fmt::Formatter) -> ::std::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



