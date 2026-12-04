**rodio > source > zero**

# Module: source::zero

## Contents

**Structs**

- [`Zero`](#zero) - An source that produces samples with value zero (silence). Depending on if

---

## rodio::source::zero::Zero

*Struct*

An source that produces samples with value zero (silence). Depending on if
it where created with [`Zero::new`] or [`Zero::new_samples`] it can be never
ending or finite.

**Methods:**

- `fn new(channels: ChannelCount, sample_rate: SampleRate) -> Self` - Create a new source that never ends and produces total silence.
- `fn new_samples(channels: ChannelCount, sample_rate: SampleRate, num_samples: usize) -> Self` - Create a new source that never ends and produces total silence.

**Traits:** Copy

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
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



