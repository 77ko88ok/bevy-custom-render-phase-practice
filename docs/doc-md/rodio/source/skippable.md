**rodio > source > skippable**

# Module: source::skippable

## Contents

**Structs**

- [`Skippable`](#skippable) - Wrap the source in a skippable. It allows ending the current source early by

---

## rodio::source::skippable::Skippable

*Struct*

Wrap the source in a skippable. It allows ending the current source early by
calling [`Skippable::skip`]. If this source is in a queue such as the Player
ending the source early is equal to skipping the source.

**Generic Parameters:**
- I

**Methods:**

- `fn skip(self: & mut Self)` - Skips the current source
- `fn inner(self: &Self) -> &I` - Returns a reference to the inner source.
- `fn inner_mut(self: & mut Self) -> & mut I` - Returns a mutable reference to the inner source.
- `fn into_inner(self: Self) -> I` - Returns the inner source.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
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



