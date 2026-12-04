**rodio > source > done**

# Module: source::done

## Contents

**Structs**

- [`Done`](#done) - When the inner source is empty this decrements a `AtomicUsize`.

---

## rodio::source::done::Done

*Struct*

When the inner source is empty this decrements a `AtomicUsize`.

**Generic Parameters:**
- I

**Methods:**

- `fn new(input: I, signal: Arc<AtomicUsize>) -> Done<I>` - When the inner source is empty the AtomicUsize passed in is decremented.
- `fn inner(self: &Self) -> &I` - Returns a reference to the inner source.
- `fn inner_mut(self: & mut Self) -> & mut I` - Returns a mutable reference to the inner source.
- `fn into_inner(self: Self) -> I` - Returns the inner source.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<I as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Source**
  - `fn current_span_len(self: &Self) -> Option<usize>`
  - `fn channels(self: &Self) -> ChannelCount`
  - `fn sample_rate(self: &Self) -> SampleRate`
  - `fn total_duration(self: &Self) -> Option<Duration>`
  - `fn try_seek(self: & mut Self, pos: Duration) -> Result<(), SeekError>`



