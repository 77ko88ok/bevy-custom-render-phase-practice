**rodio > source > take**

# Module: source::take

## Contents

**Structs**

- [`TakeDuration`](#takeduration) - A source that truncates the given source to a certain duration.

---

## rodio::source::take::TakeDuration

*Struct*

A source that truncates the given source to a certain duration.

**Generic Parameters:**
- I

**Methods:**

- `fn inner(self: &Self) -> &I` - Returns a reference to the inner source.
- `fn inner_mut(self: & mut Self) -> & mut I` - Returns a mutable reference to the inner source.
- `fn into_inner(self: Self) -> I` - Returns the inner source.
- `fn set_filter_fadeout(self: & mut Self)` - Make the truncated source end with a FadeOut. The fadeout covers the
- `fn clear_filter(self: & mut Self)` - Remove any filter set.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Source**
  - `fn current_span_len(self: &Self) -> Option<usize>`
  - `fn channels(self: &Self) -> ChannelCount`
  - `fn sample_rate(self: &Self) -> SampleRate`
  - `fn total_duration(self: &Self) -> Option<Duration>`
  - `fn try_seek(self: & mut Self, pos: Duration) -> Result<(), SeekError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<I as Iterator>::Item>`



