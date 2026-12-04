**rodio > source > linear_ramp**

# Module: source::linear_ramp

## Contents

**Structs**

- [`LinearGainRamp`](#lineargainramp) - Filter that adds a linear gain ramp to the source over a given time range.

---

## rodio::source::linear_ramp::LinearGainRamp

*Struct*

Filter that adds a linear gain ramp to the source over a given time range.

**Generic Parameters:**
- I

**Methods:**

- `fn inner(self: &Self) -> &I` - Returns a reference to the inner source.
- `fn inner_mut(self: & mut Self) -> & mut I` - Returns a mutable reference to the inner source.
- `fn into_inner(self: Self) -> I` - Returns the inner source.

**Traits:** ExactSizeIterator

**Trait Implementations:**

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
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<I as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



