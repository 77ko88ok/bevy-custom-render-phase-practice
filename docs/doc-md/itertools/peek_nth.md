**itertools > peek_nth**

# Module: peek_nth

## Contents

**Structs**

- [`PeekNth`](#peeknth) - See [`peek_nth()`] for more information.

**Functions**

- [`peek_nth`](#peek_nth) - A drop-in replacement for [`std::iter::Peekable`] which adds a `peek_nth`

---

## itertools::peek_nth::PeekNth

*Struct*

See [`peek_nth()`] for more information.

**Generic Parameters:**
- I

**Methods:**

- `fn peek(self: & mut Self) -> Option<&<I as >::Item>` - Works exactly like the `peek` method in [`std::iter::Peekable`].
- `fn peek_mut(self: & mut Self) -> Option<& mut <I as >::Item>` - Works exactly like the `peek_mut` method in [`std::iter::Peekable`].
- `fn peek_nth(self: & mut Self, n: usize) -> Option<&<I as >::Item>` - Returns a reference to the `nth` value without advancing the iterator.
- `fn peek_nth_mut(self: & mut Self, n: usize) -> Option<& mut <I as >::Item>` - Returns a mutable reference to the `nth` value without advancing the iterator.
- `fn next_if<impl FnOnce(&I::Item) -> bool>(self: & mut Self, func: impl Trait) -> Option<<I as >::Item>` - Works exactly like the `next_if` method in [`std::iter::Peekable`].
- `fn next_if_eq<T>(self: & mut Self, expected: &T) -> Option<<I as >::Item>` - Works exactly like the `next_if_eq` method in [`std::iter::Peekable`].

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **PeekingNext**
  - `fn peeking_next<F>(self: & mut Self, accept: F) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## itertools::peek_nth::peek_nth

*Function*

A drop-in replacement for [`std::iter::Peekable`] which adds a `peek_nth`
method allowing the user to `peek` at a value several iterations forward
without advancing the base iterator.

This differs from `multipeek` in that subsequent calls to `peek` or
`peek_nth` will always return the same value until `next` is called
(making `reset_peek` unnecessary).

```rust
fn peek_nth<I>(iterable: I) -> PeekNth<<I as >::IntoIter>
```



