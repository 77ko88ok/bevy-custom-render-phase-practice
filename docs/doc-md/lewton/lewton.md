**lewton**

# Module: lewton

## Contents

**Modules**

- [`audio`](#audio) - Audio packet decoding
- [`header`](#header) - Header decoding
- [`inside_ogg`](#inside_ogg) - Higher-level utilities for Ogg streams and files
- [`samples`](#samples) - Traits for sample formats

**Enums**

- [`VorbisError`](#vorbiserror) - Errors that can occur during decoding

---

## lewton::VorbisError

*Enum*

Errors that can occur during decoding

**Variants:**
- `BadAudio(audio::AudioReadError)`
- `BadHeader(header::HeaderReadError)`
- `OggError(OggReadError)`

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(err: audio::AudioReadError) -> VorbisError`
- **From**
  - `fn from(err: header::HeaderReadError) -> VorbisError`
- **From**
  - `fn from(err: OggReadError) -> VorbisError`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut std::fmt::Formatter) -> Result<(), std::fmt::Error>`



## Module: audio

Audio packet decoding

This module decodes the audio packets given to it.



## Module: header

Header decoding

This module takes care of decoding of the three vorbis headers:

1. Identification
2. Comment
3. Setup

It builds only on the internal bitpacking layer and the internal
huffman tree handling mod. Everything else about the headers is
decoded in this mod.



## Module: inside_ogg

Higher-level utilities for Ogg streams and files

This module provides higher level access to the library functionality,
and useful helper methods for the Ogg `PacketReader` struct.



## Module: samples

Traits for sample formats



