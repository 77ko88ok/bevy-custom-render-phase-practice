**rodio > source > buffered**

# Module: source::buffered

## Contents

**Structs**

- [`Buffered`](#buffered) - Iterator that at the same time extracts data from the iterator and stores it in a buffer.

---

## rodio::source::buffered::Buffered

*Struct*

Iterator that at the same time extracts data from the iterator and stores it in a buffer.

**Generic Parameters:**
- I

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Buffered<I>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<I as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Source**
  - `fn current_span_len(self: &Self) -> Option<usize>`
  - `fn channels(self: &Self) -> ChannelCount`
  - `fn sample_rate(self: &Self) -> SampleRate`
  - `fn total_duration(self: &Self) -> Option<Duration>`
  - `fn try_seek(self: & mut Self, _: Duration) -> Result<(), SeekError>` - Can not support seek, in the end state we lose the underlying source



