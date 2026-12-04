**rodio > source > position**

# Module: source::position

## Contents

**Structs**

- [`TrackPosition`](#trackposition) - Tracks the elapsed duration since the start of the underlying source.

---

## rodio::source::position::TrackPosition

*Struct*

Tracks the elapsed duration since the start of the underlying source.

**Generic Parameters:**
- I

**Methods:**

- `fn get_pos(self: &Self) -> Duration` - Returns the position of the underlying source relative to its start.
- `fn inner(self: &Self) -> &I` - Returns a reference to the inner source.
- `fn inner_mut(self: & mut Self) -> & mut I` - Returns a mutable reference to the inner source.
- `fn into_inner(self: Self) -> I` - Returns the inner source.

**Trait Implementations:**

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



