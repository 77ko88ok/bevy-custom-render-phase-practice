**rodio > source > chirp**

# Module: source::chirp

## Contents

**Structs**

- [`Chirp`](#chirp) - Generate a sine wave with an instantaneous frequency that changes/sweeps linearly over time.

**Functions**

- [`chirp`](#chirp) - Convenience function to create a new `Chirp` source.

---

## rodio::source::chirp::Chirp

*Struct*

Generate a sine wave with an instantaneous frequency that changes/sweeps linearly over time.
At the end of the chirp, once the `end_frequency` is reached, the source is exhausted.

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Source**
  - `fn current_span_len(self: &Self) -> Option<usize>`
  - `fn channels(self: &Self) -> ChannelCount`
  - `fn sample_rate(self: &Self) -> SampleRate`
  - `fn total_duration(self: &Self) -> Option<Duration>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## rodio::source::chirp::chirp

*Function*

Convenience function to create a new `Chirp` source.

```rust
fn chirp(sample_rate: crate::SampleRate, start_frequency: crate::Float, end_frequency: crate::Float, duration: std::time::Duration) -> Chirp
```



