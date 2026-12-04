**itertools > repeatn**

# Module: repeatn

## Contents

**Structs**

- [`RepeatN`](#repeatn) - An iterator that produces *n* repetitions of an element.

**Functions**

- [`repeat_n`](#repeat_n) - Create an iterator that produces `n` repetitions of `element`.

---

## itertools::repeatn::RepeatN

*Struct*

An iterator that produces *n* repetitions of an element.

See [`repeat_n()`](crate::repeat_n) for more information.

**Generic Parameters:**
- A

**Traits:** ExactSizeIterator, FusedIterator

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PeekingNext**
  - `fn peeking_next<F>(self: & mut Self, accept: F) -> Option<<Self as >::Item>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn rfold<B, F>(self: Self, init: B, f: F) -> B`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## itertools::repeatn::repeat_n

*Function*

Create an iterator that produces `n` repetitions of `element`.

```rust
fn repeat_n<A>(element: A, n: usize) -> RepeatN<A>
```



