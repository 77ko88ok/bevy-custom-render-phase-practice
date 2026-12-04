**rodio > decoder**

# Module: decoder

## Contents

**Modules**

- [`builder`](#builder) - Builder pattern for configuring and constructing decoders.

**Structs**

- [`Decoder`](#decoder) - Source of audio samples decoded from an input stream.
- [`LoopedDecoder`](#loopeddecoder) - Source of audio samples from decoding a file that never ends.

**Enums**

- [`DecoderError`](#decodererror) - Errors that can occur when creating a decoder.

---

## rodio::decoder::Decoder

*Struct*

Source of audio samples decoded from an input stream.
See the [module-level documentation](self) for examples and usage.

**Generic Parameters:**
- R

**Tuple Struct**: `()`

**Methods:**

- `fn builder() -> DecoderBuilder<R>` - Returns a builder for creating a new decoder with customizable settings.
- `fn new(data: R) -> Result<Self, DecoderError>` - Builds a new decoder with default settings.
- `fn new_looped(data: R) -> Result<LoopedDecoder<R>, DecoderError>` - Builds a new looped decoder with default settings.
- `fn new_vorbis(data: R) -> Result<Self, DecoderError>` - Builds a new decoder with Vorbis format hint.

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **TryFrom**
  - `fn try_from(data: std::io::Cursor<T>) -> Result<Self, <Self as >::Error>`
- **TryFrom**
  - `fn try_from(file: std::fs::File) -> Result<Self, <Self as >::Error>`
- **Source**
  - `fn current_span_len(self: &Self) -> Option<usize>`
  - `fn channels(self: &Self) -> ChannelCount`
  - `fn sample_rate(self: &Self) -> SampleRate`
  - `fn total_duration(self: &Self) -> Option<Duration>`
  - `fn try_seek(self: & mut Self, pos: Duration) -> Result<(), SeekError>`
- **TryFrom**
  - `fn try_from(data: BufReader<R>) -> Result<Self, <Self as >::Error>`



## rodio::decoder::DecoderError

*Enum*

Errors that can occur when creating a decoder.

**Variants:**
- `UnrecognizedFormat` - The format of the data has not been recognized.
- `IoError(String)` - An IO error occurred while reading, writing, or seeking the stream.

**Traits:** Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## rodio::decoder::LoopedDecoder

*Struct*

Source of audio samples from decoding a file that never ends.
When the end of the file is reached, the decoder starts again from the beginning.

A `LoopedDecoder` will attempt to seek back to the start of the stream when it reaches
the end. If seeking fails for any reason (like IO errors), iteration will stop.

# Examples

```no_run
use std::fs::File;
use rodio::Decoder;

let file = File::open("audio.mp3").unwrap();
let looped_decoder = Decoder::new_looped(file).unwrap();
```

**Generic Parameters:**
- R

**Trait Implementations:**

- **Source**
  - `fn current_span_len(self: &Self) -> Option<usize>` - Returns the current span length of the underlying decoder.
  - `fn channels(self: &Self) -> ChannelCount` - Returns the number of channels in the audio stream.
  - `fn sample_rate(self: &Self) -> SampleRate` - Returns the sample rate of the audio stream.
  - `fn total_duration(self: &Self) -> Option<Duration>` - Returns the total duration of this audio source.
  - `fn try_seek(self: & mut Self, pos: Duration) -> Result<(), SeekError>` - Attempts to seek to a specific position in the audio stream.
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>` - Returns the next sample in the audio stream.
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)` - Returns the size hint for this iterator.



## Module: builder

Builder pattern for configuring and constructing decoders.

This module provides a flexible builder API for creating decoders with custom settings.
The builder allows configuring format hints, seeking behavior, byte length and other
parameters that affect decoder behavior.

# Examples

```no_run
use std::fs::File;
use rodio::Decoder;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = File::open("audio.mp3")?;
    let len = file.metadata()?.len();

    Decoder::builder()
        .with_data(file)
        .with_byte_len(len)      // Enable seeking and duration calculation
        .with_hint("mp3")        // Optional format hint
        .with_gapless(true)      // Enable gapless playback
        .build()?;

    // Use the decoder...
    Ok(())
}
```

# Settings

The following settings can be configured:

- `byte_len` - Total length of the input data in bytes
- `hint` - Format hint like "mp3", "wav", etc
- `mime_type` - MIME type hint for container formats
- `seekable` - Whether seeking operations are enabled
- `gapless` - Enable gapless playback
- `coarse_seek` - Use faster but less precise seeking



