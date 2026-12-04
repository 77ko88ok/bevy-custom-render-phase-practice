**rodio > source > mix**

# Module: source::mix

## Contents

**Structs**

- [`Mix`](#mix) - Filter that modifies each sample by a given value.

---

## rodio::source::mix::Mix

*Struct*

Filter that modifies each sample by a given value.

**Generic Parameters:**
- I1
- I2

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Source**
  - `fn current_span_len(self: &Self) -> Option<usize>`
  - `fn channels(self: &Self) -> ChannelCount`
  - `fn sample_rate(self: &Self) -> SampleRate`
  - `fn total_duration(self: &Self) -> Option<Duration>`
  - `fn try_seek(self: & mut Self, _: Duration) -> Result<(), SeekError>` - Will only attempt a seek if both underlying sources support seek.
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<I1 as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



