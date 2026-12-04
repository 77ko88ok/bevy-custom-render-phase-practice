**rodio > common**

# Module: common

## Contents

**Type Aliases**

- [`BitDepth`](#bitdepth) - Number of bits per sample. Can never be zero.
- [`ChannelCount`](#channelcount) - Number of channels in a stream. Can never be Zero
- [`Float`](#float) - Floating point type used for internal calculations. Can be configured to be
- [`Sample`](#sample) - Represents value of a single sample.
- [`SampleRate`](#samplerate) - Sample rate (a frame rate or samples per second per channel).

---

## rodio::common::BitDepth

*Type Alias*: `std::num::NonZero<u32>`

Number of bits per sample. Can never be zero.



## rodio::common::ChannelCount

*Type Alias*: `std::num::NonZero<u16>`

Number of channels in a stream. Can never be Zero



## rodio::common::Float

*Type Alias*: `f32`

Floating point type used for internal calculations. Can be configured to be
either `f32` (default) or `f64` using the `64bit` feature flag.



## rodio::common::Sample

*Type Alias*: `Float`

Represents value of a single sample.
Silence corresponds to the value `0.0`. The expected amplitude range is  -1.0...1.0.
Values below and above this range are clipped in conversion to other sample types.
Use conversion traits from [dasp_sample] crate or [crate::conversions::SampleTypeConverter]
to convert between sample types if necessary.



## rodio::common::SampleRate

*Type Alias*: `std::num::NonZero<u32>`

Sample rate (a frame rate or samples per second per channel).



