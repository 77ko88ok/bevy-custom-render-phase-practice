**itertools > multipeek_impl**

# Module: multipeek_impl

## Contents

**Structs**

- [`MultiPeek`](#multipeek) - See [`multipeek()`] for more information.

**Functions**

- [`multipeek`](#multipeek) - An iterator adaptor that allows the user to peek at multiple `.next()`

---

## itertools::multipeek_impl::MultiPeek

*Struct*

See [`multipeek()`] for more information.

**Generic Parameters:**
- I

**Methods:**

- `fn peek(self: & mut Self) -> Option<&<I as >::Item>` - Works exactly like `.next()` with the only difference that it doesn't
- `fn reset_peek(self: & mut Self)` - Reset the peeking “cursor”

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **PeekingNext**
  - `fn peeking_next<F>(self: & mut Self, accept: F) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## itertools::multipeek_impl::multipeek

*Function*

An iterator adaptor that allows the user to peek at multiple `.next()`
values without advancing the base iterator.

[`IntoIterator`] enabled version of [`Itertools::multipeek`].

```rust
fn multipeek<I>(iterable: I) -> MultiPeek<<I as >::IntoIter>
```



