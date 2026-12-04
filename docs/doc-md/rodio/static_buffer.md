**rodio > static_buffer**

# Module: static_buffer

## Contents

**Structs**

- [`StaticSamplesBuffer`](#staticsamplesbuffer) - A buffer of samples treated as a source.

---

## rodio::static_buffer::StaticSamplesBuffer

*Struct*

A buffer of samples treated as a source.

**Methods:**

- `fn new(channels: ChannelCount, sample_rate: SampleRate, data: &'static [Sample]) -> StaticSamplesBuffer` - Builds a new `StaticSamplesBuffer`.

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Source**
  - `fn current_span_len(self: &Self) -> Option<usize>`
  - `fn channels(self: &Self) -> ChannelCount`
  - `fn sample_rate(self: &Self) -> SampleRate`
  - `fn total_duration(self: &Self) -> Option<Duration>`
  - `fn try_seek(self: & mut Self, _: Duration) -> Result<(), SeekError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



