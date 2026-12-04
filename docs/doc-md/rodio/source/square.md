**rodio > source > square**

# Module: source::square

## Contents

**Structs**

- [`SquareWave`](#squarewave) - An infinite source that produces a square wave.

---

## rodio::source::square::SquareWave

*Struct*

An infinite source that produces a square wave.

Always has a sample rate of 48kHz and one channel.

This source is a thin interface on top of `SignalGenerator` provided for
your convenience.

**Methods:**

- `fn new(freq: f32) -> SquareWave` - The frequency of the sine.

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



