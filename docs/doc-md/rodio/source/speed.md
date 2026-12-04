**rodio > source > speed**

# Module: source::speed

## Contents

**Structs**

- [`Speed`](#speed) - Filter that modifies each sample by a given value.

---

## rodio::source::speed::Speed

*Struct*

Filter that modifies each sample by a given value.

**Generic Parameters:**
- I

**Methods:**

- `fn set_factor(self: & mut Self, factor: f32)` - Modifies the speed factor.
- `fn inner(self: &Self) -> &I` - Returns a reference to the inner source.
- `fn inner_mut(self: & mut Self) -> & mut I` - Returns a mutable reference to the inner source.
- `fn into_inner(self: Self) -> I` - Returns the inner source.

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<I as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Source**
  - `fn current_span_len(self: &Self) -> Option<usize>`
  - `fn channels(self: &Self) -> ChannelCount`
  - `fn sample_rate(self: &Self) -> SampleRate`
  - `fn total_duration(self: &Self) -> Option<Duration>`
  - `fn try_seek(self: & mut Self, pos: Duration) -> Result<(), SeekError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



