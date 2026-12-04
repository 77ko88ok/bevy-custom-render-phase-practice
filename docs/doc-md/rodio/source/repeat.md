**rodio > source > repeat**

# Module: source::repeat

## Contents

**Structs**

- [`Repeat`](#repeat) - A source that repeats the given source.

---

## rodio::source::repeat::Repeat

*Struct*

A source that repeats the given source.

**Generic Parameters:**
- I

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Repeat<I>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<I as Iterator>::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Source**
  - `fn current_span_len(self: &Self) -> Option<usize>`
  - `fn channels(self: &Self) -> ChannelCount`
  - `fn sample_rate(self: &Self) -> SampleRate`
  - `fn total_duration(self: &Self) -> Option<Duration>`
  - `fn try_seek(self: & mut Self, pos: Duration) -> Result<(), SeekError>`



