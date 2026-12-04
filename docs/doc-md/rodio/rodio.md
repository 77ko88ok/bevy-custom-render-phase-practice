**rodio**

# Module: rodio

## Contents

**Modules**

- [`buffer`](#buffer) - A simple source of samples coming from a buffer.
- [`conversions`](#conversions) - This module contains functions that convert from one PCM format to another.
- [`decoder`](#decoder) - Decodes audio samples from various audio file formats.
- [`math`](#math) - Math utilities for audio processing.
- [`mixer`](#mixer) - Mixer that plays multiple sounds at the same time.
- [`queue`](#queue) - Queue that plays sounds one after the other.
- [`source`](#source) - Sources of sound and various filters.
- [`static_buffer`](#static_buffer) - A simple source of samples coming from a static buffer.
- [`stream`](#stream) - Output audio via the OS via mixers or play directly

**Macros**

- [`nz`](#nz) - Utility macro for getting a `NonZero` from a literal. Especially

---

## Module: buffer

A simple source of samples coming from a buffer.

The `SamplesBuffer` struct can be used to treat a list of values as a `Source`.

# Example

```
use rodio::buffer::SamplesBuffer;
use core::num::NonZero;
let _ = SamplesBuffer::new(NonZero::new(1).unwrap(), NonZero::new(44100).unwrap(), vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
```




## Module: conversions

This module contains functions that convert from one PCM format to another.

This includes conversion between sample formats, channels or sample rates.



## Module: decoder

Decodes audio samples from various audio file formats.

This module provides decoders for common audio formats like MP3, WAV, Vorbis and FLAC.
It supports both one-shot playback and looped playback of audio files.

# Usage

The simplest way to decode files (automatically sets up seeking and duration):
```no_run
use std::fs::File;
use rodio::Decoder;

let file = File::open("audio.mp3").unwrap();
let decoder = Decoder::try_from(file).unwrap();  // Automatically sets byte_len from metadata
```

For more control over decoder settings, use the builder pattern:
```no_run
use std::fs::File;
use rodio::Decoder;

let file = File::open("audio.mp3").unwrap();
let len = file.metadata().unwrap().len();

let decoder = Decoder::builder()
    .with_data(file)
    .with_byte_len(len)      // Enable seeking and duration calculation
    .with_seekable(true)     // Enable seeking operations
    .with_hint("mp3")        // Optional format hint
    .with_gapless(true)      // Enable gapless playback
    .build()
    .unwrap();
```

# Features

The following audio formats are supported based on enabled features:

- `wav` - WAV format support
- `flac` - FLAC format support
- `vorbis` - Vorbis format support
- `mp3` - MP3 format support via minimp3
- `symphonia` - Enhanced format support via the Symphonia backend

When using `symphonia`, additional formats like AAC and MP4 containers become available
if the corresponding features are enabled.



## Module: math

Math utilities for audio processing.



## Module: mixer

Mixer that plays multiple sounds at the same time.



## rodio::nz

*Declarative Macro*

Utility macro for getting a `NonZero` from a literal. Especially
useful for passing in `ChannelCount` and `Samplerate`.
Equivalent to: `const { core::num::NonZero::new($n).unwrap() }`

# Example
```
use rodio::nz;
use rodio::static_buffer::StaticSamplesBuffer;
let buffer = StaticSamplesBuffer::new(nz!(2), nz!(44_100), &[0.0, 0.5, 0.0, 0.5]);
```

# Panics
If the literal passed in is zero this panicks.

```rust
macro_rules! nz {
    ($n:literal) => { ... };
}
```



## Module: queue

Queue that plays sounds one after the other.



## Module: source

Sources of sound and various filters.



## Module: static_buffer

A simple source of samples coming from a static buffer.

The `StaticSamplesBuffer` struct can be used to treat a list of values as a `Source`.

# Example

```
use rodio::static_buffer::StaticSamplesBuffer;
use core::num::NonZero;
let _ = StaticSamplesBuffer::new(NonZero::new(1).unwrap(), NonZero::new(44100).unwrap(), &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
```




## Module: stream

Output audio via the OS via mixers or play directly

This module provides a builder that's used to configure and open audio output. Once
opened sources can be mixed into the output via `DeviceSink::mixer`.

There is also a convenience function `play` for using that output mixer to
play a single sound.

# Buffer size
Rodio configures a default buffer size of 100ms latency regardless of the
system default. This is to get a good _"out of the box experience"_ on all
systems as we found out that the system default is sometimes set completely
wrong. That would lead to audio playback breaking apparently randomly on
some systems.

You can manually specify the buffer size if you want lower latency. For more
info see [buffer_size](DeviceSinkBuilder::with_buffer_size).

If you find a good way to reliably get a good buffer size on all platforms
please contribute your solution to us!



