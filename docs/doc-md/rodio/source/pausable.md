**rodio > source > pausable**

# Module: source::pausable

## Contents

**Structs**

- [`Pausable`](#pausable) - Wraps a source and makes it pausable by calling [`Pausable::set_paused`] on

---

## rodio::source::pausable::Pausable

*Struct*

Wraps a source and makes it pausable by calling [`Pausable::set_paused`] on
this object. When the source is paused it returns zero value samples.

You can usually still use this from another source wrapping this one by
calling `inner_mut` on it. Similarly this provides [`Pausable::inner`] and
mutable/destructing variants for accessing the underlying source.

**Generic Parameters:**
- I

**Methods:**

- `fn set_paused(self: & mut Self, paused: bool)` - Sets whether the filter applies.
- `fn is_paused(self: &Self) -> bool` - Indicates if the data source is in a paused state.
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



