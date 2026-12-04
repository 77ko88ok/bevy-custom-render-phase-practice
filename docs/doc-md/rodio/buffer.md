**rodio > buffer**

# Module: buffer

## Contents

**Structs**

- [`SamplesBuffer`](#samplesbuffer) - A buffer of samples treated as a source.

---

## rodio::buffer::SamplesBuffer

*Struct*

A buffer of samples treated as a source.

**Methods:**

- `fn new<D>(channels: ChannelCount, sample_rate: SampleRate, data: D) -> Self` - Builds a new `SamplesBuffer`.

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Source**
  - `fn current_span_len(self: &Self) -> Option<usize>`
  - `fn channels(self: &Self) -> ChannelCount`
  - `fn sample_rate(self: &Self) -> SampleRate`
  - `fn total_duration(self: &Self) -> Option<Duration>`
  - `fn try_seek(self: & mut Self, pos: Duration) -> Result<(), SeekError>` - This jumps in memory till the sample for `pos`.
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



