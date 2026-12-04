**rodio > source > uniform**

# Module: source::uniform

## Contents

**Structs**

- [`UniformSourceIterator`](#uniformsourceiterator) - An iterator that reads from a `Source` and converts the samples to a

---

## rodio::source::uniform::UniformSourceIterator

*Struct*

An iterator that reads from a `Source` and converts the samples to a
specific type, sample-rate and channels count.

It implements `Source` as well, but all the data is guaranteed to be in a
single span whose channels and samples rate have been passed to `new`.

**Generic Parameters:**
- I

**Methods:**

- `fn new(input: I, target_channels: ChannelCount, target_sample_rate: SampleRate) -> UniformSourceIterator<I>` - Wrap a `Source` and lazily convert its samples to a specific type,

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Source**
  - `fn current_span_len(self: &Self) -> Option<usize>`
  - `fn channels(self: &Self) -> ChannelCount`
  - `fn sample_rate(self: &Self) -> SampleRate`
  - `fn total_duration(self: &Self) -> Option<Duration>`
  - `fn try_seek(self: & mut Self, pos: Duration) -> Result<(), SeekError>`



