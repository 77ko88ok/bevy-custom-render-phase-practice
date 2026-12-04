**rodio > source > from_iter**

# Module: source::from_iter

## Contents

**Structs**

- [`FromIter`](#fromiter) - A source that chains sources provided by an iterator.

**Functions**

- [`from_iter`](#from_iter) - Builds a source that chains sources provided by an iterator.

---

## rodio::source::from_iter::FromIter

*Struct*

A source that chains sources provided by an iterator.

**Generic Parameters:**
- I

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Source**
  - `fn current_span_len(self: &Self) -> Option<usize>`
  - `fn channels(self: &Self) -> ChannelCount`
  - `fn sample_rate(self: &Self) -> SampleRate`
  - `fn total_duration(self: &Self) -> Option<Duration>`
  - `fn try_seek(self: & mut Self, pos: Duration) -> Result<(), SeekError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## rodio::source::from_iter::from_iter

*Function*

Builds a source that chains sources provided by an iterator.

The `iterator` parameter is an iterator that produces a source. The source is then played.
Whenever the source ends, the `iterator` is used again in order to produce the source that is
played next.

If the `iterator` produces `None`, then the sound ends.

```rust
fn from_iter<I>(iterator: I) -> FromIter<<I as >::IntoIter>
```



