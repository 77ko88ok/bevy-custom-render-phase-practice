**rodio > source > limit**

# Module: source::limit

## Contents

**Structs**

- [`Limit`](#limit) - A source filter that applies audio limiting to prevent peaks from exceeding a threshold.
- [`LimitSettings`](#limitsettings) - Configuration settings for audio limiting.

---

## rodio::source::limit::Limit

*Struct*

A source filter that applies audio limiting to prevent peaks from exceeding a threshold.

This filter reduces the amplitude of audio signals that exceed the configured threshold
level, helping to prevent clipping and maintain consistent output levels. The limiter
automatically adapts to mono, stereo, or multi-channel audio sources by using the
appropriate internal implementation.

# How It Works

The limiter detects peaks in each audio channel independently but applies gain reduction
uniformly across all channels. This preserves stereo imaging while ensuring that loud
peaks in any channel are controlled. The limiting uses:

- **Soft-knee compression**: Gradual gain reduction around the threshold
- **Attack/release timing**: Configurable response speed to level changes
- **Peak detection**: Tracks maximum levels across all channels
- **Gain smoothing**: Prevents audible artifacts from rapid gain changes

# Created By

Use [`Source::limit()`] with [`LimitSettings`] to create a `Limit` source:

```
use rodio::source::{SineWave, Source};
use rodio::source::LimitSettings;
use std::time::Duration;

let source = SineWave::new(440.0).amplify(2.0);
let settings = LimitSettings::default()
    .with_threshold(-6.0)  // -6 dBFS threshold
    .with_attack(Duration::from_millis(5))
    .with_release(Duration::from_millis(100));
let limited = source.limit(settings);
```

# Performance

The limiter automatically selects the most efficient implementation based on channel count:
- **Mono**: Single-channel optimized processing
- **Stereo**: Two-channel optimized with interleaved processing
- **Multi-channel**: Generic implementation for 3+ channels

# Channel Count Stability

**Important**: The limiter is optimized for sources with fixed channel counts.
Most audio files (music, podcasts, etc.) maintain constant channel counts,
making this optimization safe and beneficial.

If the underlying source changes channel count mid-stream (rare), the limiter
will continue to function but performance may be degraded. For such cases,
recreate the limiter when the channel count changes.

# Type Parameters

* `I` - The input audio source type that implements [`Source`]

**Generic Parameters:**
- I

**Tuple Struct**: `()`

**Methods:**

- `fn inner(self: &Self) -> &I` - Returns a reference to the inner audio source.
- `fn inner_mut(self: & mut Self) -> & mut I` - Returns a mutable reference to the inner audio source.
- `fn into_inner(self: Self) -> I` - Consumes the limiter and returns the inner audio source.

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>` - Provides the next limited sample.
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)` - Provides size hints from the inner limiter.
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Source**
  - `fn current_span_len(self: &Self) -> Option<usize>`
  - `fn sample_rate(self: &Self) -> SampleRate`
  - `fn channels(self: &Self) -> ChannelCount`
  - `fn total_duration(self: &Self) -> Option<Duration>`
  - `fn try_seek(self: & mut Self, position: Duration) -> Result<(), SeekError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## rodio::source::limit::LimitSettings

*Struct*

Configuration settings for audio limiting.

This struct defines how the limiter behaves, including when to start limiting
(threshold), how gradually to apply it (knee width), and how quickly to respond
to level changes (attack/release times).

# Parameters

* **Threshold** - Level in dB where limiting begins (must be negative, typically -1 to -6 dB)
* **Knee Width** - Range in dB over which limiting gradually increases (wider = smoother)
* **Attack** - Time to respond to level increases (shorter = faster but may distort)
* **Release** - Time to recover after level decreases (longer = smoother)

# Examples

## Basic Usage

```rust
use rodio::source::{SineWave, Source, LimitSettings};
use std::time::Duration;

// Use default settings (-1 dB threshold, 4 dB knee, 5ms attack, 100ms release)
let source = SineWave::new(440.0).amplify(2.0);
let limited = source.limit(LimitSettings::default());
```

## Custom Settings with Builder Pattern

```rust
use rodio::source::{SineWave, Source, LimitSettings};
use std::time::Duration;

let source = SineWave::new(440.0).amplify(3.0);
let settings = LimitSettings::new()
    .with_threshold(-6.0)                    // Limit peaks above -6dB
    .with_knee_width(2.0)                    // 2dB soft knee for smooth limiting
    .with_attack(Duration::from_millis(3))   // Fast 3ms attack
    .with_release(Duration::from_millis(50)); // 50ms release

let limited = source.limit(settings);
```

## Common Adjustments

```rust
use rodio::source::LimitSettings;
use std::time::Duration;

// More headroom for dynamic content
let conservative = LimitSettings::default()
    .with_threshold(-3.0)                    // More headroom
    .with_knee_width(6.0);                   // Wide knee for transparency

// Tighter control for broadcast/streaming
let broadcast = LimitSettings::default()
    .with_knee_width(2.0)                     // Narrower knee for firmer limiting
    .with_attack(Duration::from_millis(3))    // Faster attack
    .with_release(Duration::from_millis(50)); // Faster release
```
Configuration settings for audio limiting.

# dB vs. dBFS Reference

This limiter uses **dBFS (decibels relative to Full Scale)** for all level measurements:
- **0 dBFS** = maximum possible digital level (1.0 in linear scale)
- **Negative dBFS** = levels below maximum (e.g., -6 dBFS = 0.5 in linear scale)
- **Positive dBFS** = levels above maximum (causes digital clipping)

Unlike absolute dB measurements (dB SPL), dBFS is relative to the digital system's
maximum representable value, making it the standard for digital audio processing.

## Common dBFS Reference Points
- **0 dBFS**: Digital maximum (clipping threshold)
- **-1 dBFS**: Just below clipping (tight limiting)
- **-3 dBFS**: Moderate headroom (balanced limiting)
- **-6 dBFS**: Generous headroom (gentle limiting)
- **-12 dBFS**: Conservative level (preserves significant dynamics)
- **-20 dBFS**: Very quiet level (background/ambient sounds)

**Fields:**
- `threshold: crate::Float` - Level where limiting begins (dBFS, must be negative).
- `knee_width: crate::Float` - Range over which limiting gradually increases (dB).
- `attack: std::time::Duration` - Time to respond to level increases
- `release: std::time::Duration` - Time to recover after level decreases

**Methods:**

- `fn new() -> Self` - Creates new limit settings with default values.
- `fn dynamic_content() -> Self` - Creates settings optimized for dynamic content like music and sound effects.
- `fn broadcast() -> Self` - Creates settings optimized for broadcast and streaming applications.
- `fn mastering() -> Self` - Creates settings optimized for mastering and final audio production.
- `fn live_performance() -> Self` - Creates settings optimized for live performance and real-time applications.
- `fn gaming() -> Self` - Creates settings optimized for gaming and interactive audio.
- `fn with_threshold(self: Self, threshold: Float) -> Self` - Sets the threshold level where limiting begins.
- `fn with_knee_width(self: Self, knee_width: Float) -> Self` - Sets the knee width - range over which limiting gradually increases.
- `fn with_attack(self: Self, attack: Duration) -> Self` - Sets the attack time - how quickly the limiter responds to level increases.
- `fn with_release(self: Self, release: Duration) -> Self` - Sets the release time - how quickly the limiter recovers after level decreases.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



