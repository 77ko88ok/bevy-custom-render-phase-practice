**rodio > source**

# Module: source

## Contents

**Enums**

- [`SeekError`](#seekerror) - Occurs when `try_seek` fails because the underlying decoder has an error or

**Traits**

- [`Source`](#source) - A source of samples.

---

## rodio::source::SeekError

*Enum*

Occurs when `try_seek` fails because the underlying decoder has an error or
does not support seeking.

**Variants:**
- `NotSupported{ underlying_source: &'static str }` - One of the underlying sources does not support seeking
- `Other(std::sync::Arc<dyn std::error::Error>)` - Any other error probably in a custom Source

**Methods:**

- `fn source_intact(self: &Self) -> bool` - Will the source remain playing at its position before the seek or is it

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## rodio::source::Source

*Trait*

A source of samples.

# A quick lesson about sounds

## Sampling

A sound is a vibration that propagates through air and reaches your ears. This vibration can
be represented as an analog signal.

In order to store this signal in the computer's memory or on the disk, we perform what is
called *sampling*. This consists in choosing an interval of time (for example 20µs) and reading
the amplitude of the signal at each interval (for example, if the interval is 20µs we read the
amplitude every 20µs). By doing so we obtain a list of numerical values, each value being
called a *sample*.

Therefore, a sound can be represented in memory by a frequency and a list of samples. The
frequency is expressed in hertz and corresponds to the number of samples that have been
read per second. For example if we read one sample every 20µs, the frequency would be
50000 Hz. In reality, common values for the frequency are 44100, 48000 and 96000.

## Channels

But a frequency and a list of values only represent one signal. When you listen to a sound,
your left and right ears don't receive exactly the same signal. In order to handle this,
we usually record not one but two different signals: one for the left ear and one for the right
ear. We say that such a sound has two *channels*.

Sometimes sounds even have five or six channels, each corresponding to a location around the
head of the listener.

The standard in audio manipulation is to *interleave* the multiple channels. In other words,
in a sound with two channels the list of samples contains the first sample of the first
channel, then the first sample of the second channel, then the second sample of the first
channel, then the second sample of the second channel, and so on. The same applies if you have
more than two channels. The rodio library only supports this schema.

Therefore, in order to represent a sound in memory in fact we need three characteristics: the
frequency, the number of channels, and the list of samples.

## The `Source` trait

A Rust object that represents a sound should implement the `Source` trait.

The three characteristics that describe a sound are provided through this trait:

- The number of channels can be retrieved with `channels`.
- The frequency can be retrieved with `sample_rate`.
- The list of values can be retrieved by iterating on the source. The `Source` trait requires
  that the `Iterator` trait be implemented as well. When a `Source` returns None the
  sound has ended.

# Spans

The samples rate and number of channels of some sound sources can change by itself from time
to time.

> **Note**: As a basic example, if you play two audio files one after the other and treat the
> whole as a single source, then the channels and samples rate of that source may change at the
> transition between the two files.

However, for optimization purposes rodio supposes that the number of channels and the frequency
stay the same for long periods of time and avoids calling `channels()` and
`sample_rate` too frequently.

In order to properly handle this situation, the `current_span_len()` method should return
the number of samples that remain in the iterator before the samples rate and number of
channels can potentially change.


**Methods:**

- `current_span_len`: Returns the number of samples before the current span ends.
- `is_exhausted`: Returns true if the source is exhausted (has no more samples available).
- `channels`: Returns the number of channels. Channels are always interleaved.
- `sample_rate`: Returns the rate at which the source should be played. In number of samples per second.
- `total_duration`: Returns the total duration of this source, if known.
- `buffered`: Stores the source in a buffer in addition to returning it. This iterator can be cloned.
- `mix`: Mixes this source with another one.
- `repeat_infinite`: Repeats this source forever.
- `take_duration`: Takes a certain duration of this source and then stops.
- `delay`: Delays the sound by a certain duration.
- `skip_duration`: Immediately skips a certain duration of this source.
- `amplify`: Amplifies the sound by the given value.
- `amplify_decibel`: Amplifies the sound logarithmically by the given value.
- `amplify_normalized`: Normalized amplification in `[0.0, 1.0]` range. This method better matches the perceived
- `automatic_gain_control`: Applies automatic gain control to the sound.
- `take_crossfade_with`: Mixes this sound fading out with another sound fading in for the given duration.
- `fade_in`: Fades in the sound.
- `fade_out`: Fades out the sound.
- `limit`: Applies limiting to prevent audio peaks from exceeding a threshold.
- `linear_gain_ramp`: Applies a linear gain ramp to the sound.
- `periodic_access`: Calls the `access` closure on `Self` the first time the source is iterated and every
- `speed`: Changes the play speed of the sound. Does not adjust the samples, only the playback speed.
- `record`: Consumes the source and returns a SamplesBuffer
- `reverb`: Adds a basic reverb effect.
- `pausable`: Makes the sound pausable.
- `stoppable`: Makes the sound stoppable.
- `skippable`: Adds a method [`Skippable::skip`] for skipping this source. Skipping
- `track_position`: Start tracking the elapsed duration since the start of the underlying
- `low_pass`: Applies a low-pass filter to the source.
- `high_pass`: Applies a high-pass filter to the source.
- `low_pass_with_q`: Applies a low-pass filter to the source while allowing the q (bandwidth) to be changed.
- `high_pass_with_q`: Applies a high-pass filter to the source while allowing the q (bandwidth) to be changed.
- `distortion`: Applies a distortion effect to the sound.
- `try_seek`: Attempts to seek to a given position in the current source.



