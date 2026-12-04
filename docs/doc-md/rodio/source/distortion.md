**rodio > source > distortion**

# Module: source::distortion

## Contents

**Structs**

- [`Distortion`](#distortion) - Filter that applies a distortion effect to the source.

---

## rodio::source::distortion::Distortion

*Struct*

Filter that applies a distortion effect to the source.

**Generic Parameters:**
- I

**Methods:**

- `fn set_gain(self: & mut Self, gain: Float)` - Modifies the distortion gain.
- `fn set_threshold(self: & mut Self, threshold: Float)` - Modifies the distortion threshold.
- `fn inner(self: &Self) -> &I` - Returns a reference to the inner source.
- `fn inner_mut(self: & mut Self) -> & mut I` - Returns a mutable reference to the inner source.
- `fn into_inner(self: Self) -> I` - Returns the inner source.

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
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



