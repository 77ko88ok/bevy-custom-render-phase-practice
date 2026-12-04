**rodio > source > sawtooth**

# Module: source::sawtooth

## Contents

**Structs**

- [`SawtoothWave`](#sawtoothwave) - An infinite source that produces a sawtooth wave.

---

## rodio::source::sawtooth::SawtoothWave

*Struct*

An infinite source that produces a sawtooth wave.

Always has a sample rate of 48kHz and one channel.

This source is a thin interface on top of `SignalGenerator` provided for
your convenience.

**Methods:**

- `fn new(freq: f32) -> SawtoothWave` - The frequency of the sine.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Source**
  - `fn current_span_len(self: &Self) -> Option<usize>`
  - `fn channels(self: &Self) -> ChannelCount`
  - `fn sample_rate(self: &Self) -> SampleRate`
  - `fn total_duration(self: &Self) -> Option<Duration>`
  - `fn try_seek(self: & mut Self, duration: Duration) -> Result<(), SeekError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<Sample>`



