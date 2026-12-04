**rodio > source > stoppable**

# Module: source::stoppable

## Contents

**Structs**

- [`Stoppable`](#stoppable) - This is the same as [`Skippable`](crate::source::Skippable) see its docs

---

## rodio::source::stoppable::Stoppable

*Struct*

This is the same as [`Skippable`](crate::source::Skippable) see its docs

**Generic Parameters:**
- I

**Methods:**

- `fn stop(self: & mut Self)` - Stops the sound.
- `fn inner(self: &Self) -> &I` - Returns a reference to the inner source.
- `fn inner_mut(self: & mut Self) -> & mut I` - Returns a mutable reference to the inner source.
- `fn into_inner(self: Self) -> I` - Returns the inner source.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<I as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Source**
  - `fn current_span_len(self: &Self) -> Option<usize>`
  - `fn channels(self: &Self) -> ChannelCount`
  - `fn sample_rate(self: &Self) -> SampleRate`
  - `fn total_duration(self: &Self) -> Option<Duration>`
  - `fn try_seek(self: & mut Self, pos: Duration) -> Result<(), SeekError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



