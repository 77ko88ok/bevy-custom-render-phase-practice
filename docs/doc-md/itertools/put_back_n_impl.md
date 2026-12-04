**itertools > put_back_n_impl**

# Module: put_back_n_impl

## Contents

**Structs**

- [`PutBackN`](#putbackn) - An iterator adaptor that allows putting multiple

**Functions**

- [`put_back_n`](#put_back_n) - Create an iterator where you can put back multiple values to the front

---

## itertools::put_back_n_impl::PutBackN

*Struct*

An iterator adaptor that allows putting multiple
items in front of the iterator.

Iterator element type is `I::Item`.

**Generic Parameters:**
- I

**Methods:**

- `fn put_back(self: & mut Self, x: <I as >::Item)` - Puts `x` in front of the iterator.

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PeekingNext**
  - `fn peeking_next<F>(self: & mut Self, accept: F) -> Option<<Self as >::Item>`



## itertools::put_back_n_impl::put_back_n

*Function*

Create an iterator where you can put back multiple values to the front
of the iteration.

Iterator element type is `I::Item`.

```rust
fn put_back_n<I>(iterable: I) -> PutBackN<<I as >::IntoIter>
```



