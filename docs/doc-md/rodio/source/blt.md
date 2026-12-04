**rodio > source > blt**

# Module: source::blt

## Contents

**Structs**

- [`BltFilter`](#bltfilter) - This applies an audio filter, it can be a high or low pass filter.

---

## rodio::source::blt::BltFilter

*Struct*

This applies an audio filter, it can be a high or low pass filter.

**Generic Parameters:**
- I

**Methods:**

- `fn to_low_pass(self: & mut Self, freq: u32)` - Modifies this filter so that it becomes a low-pass filter.
- `fn to_high_pass(self: & mut Self, freq: u32)` - Modifies this filter so that it becomes a high-pass filter
- `fn to_low_pass_with_q(self: & mut Self, freq: u32, q: Float)` - Same as to_low_pass but allows the q value (bandwidth) to be changed
- `fn to_high_pass_with_q(self: & mut Self, freq: u32, q: Float)` - Same as to_high_pass but allows the q value (bandwidth) to be changed
- `fn inner(self: &Self) -> &I` - Returns a reference to the inner source.
- `fn inner_mut(self: & mut Self) -> & mut I` - Returns a mutable reference to the inner source.
- `fn into_inner(self: Self) -> I` - Returns the inner source.

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<Sample>`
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



