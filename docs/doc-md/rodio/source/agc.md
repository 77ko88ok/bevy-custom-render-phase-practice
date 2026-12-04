**rodio > source > agc**

# Module: source::agc

## Contents

**Structs**

- [`AutomaticGainControl`](#automaticgaincontrol) - Automatic Gain Control filter for maintaining consistent output levels.
- [`AutomaticGainControlSettings`](#automaticgaincontrolsettings) - Settings for the Automatic Gain Control (AGC).

---

## rodio::source::agc::AutomaticGainControl

*Struct*

Automatic Gain Control filter for maintaining consistent output levels.

This struct implements an AGC algorithm that dynamically adjusts audio levels
based on both **peak** and **RMS** (Root Mean Square) measurements.

**Generic Parameters:**
- I

**Methods:**

- `fn set_enabled(self: & mut Self, enabled: bool)` - Enable or disable AGC processing.
- `fn set_floor(self: & mut Self, floor: Option<Float>)` - Set the floor value for the AGC
- `fn inner(self: &Self) -> &I` - Returns an immutable reference to the inner source.
- `fn inner_mut(self: & mut Self) -> & mut I` - Returns a mutable reference to the inner source.

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Source**
  - `fn current_span_len(self: &Self) -> Option<usize>`
  - `fn channels(self: &Self) -> ChannelCount`
  - `fn sample_rate(self: &Self) -> SampleRate`
  - `fn total_duration(self: &Self) -> Option<Duration>`
  - `fn try_seek(self: & mut Self, pos: Duration) -> Result<(), SeekError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## rodio::source::agc::AutomaticGainControlSettings

*Struct*

Settings for the Automatic Gain Control (AGC).

This struct contains parameters that define how the AGC will function,
allowing users to customise its behaviour.

**Fields:**
- `target_level: crate::Float` - The desired output level that the AGC tries to maintain.
- `attack_time: std::time::Duration` - Time constant for gain increases (how quickly the AGC responds to level increases).
- `release_time: std::time::Duration` - Time constant for gain decreases (how quickly the AGC responds to level decreases).
- `absolute_max_gain: crate::Float` - Maximum allowable gain multiplication to prevent excessive amplification.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



