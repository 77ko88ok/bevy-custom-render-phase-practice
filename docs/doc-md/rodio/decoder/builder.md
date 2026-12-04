**rodio > decoder > builder**

# Module: decoder::builder

## Contents

**Structs**

- [`DecoderBuilder`](#decoderbuilder) - Builder for configuring and creating a decoder.
- [`Settings`](#settings) - Audio decoder configuration settings.

---

## rodio::decoder::builder::DecoderBuilder

*Struct*

Builder for configuring and creating a decoder.

This provides a flexible way to configure decoder settings before creating
the actual decoder instance.

# Examples

```no_run
use std::fs::File;
use rodio::decoder::DecoderBuilder;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = File::open("audio.mp3")?;
    let decoder = DecoderBuilder::new()
        .with_data(file)
        .with_hint("mp3")
        .with_gapless(true)
        .build()?;

    // Use the decoder...
    Ok(())
}
```

**Generic Parameters:**
- R

**Methods:**

- `fn new() -> Self` - Creates a new decoder builder with default settings.
- `fn with_data(self: Self, data: R) -> Self` - Sets the input data source to decode.
- `fn with_byte_len(self: Self, byte_len: u64) -> Self` - Sets the byte length of the stream.
- `fn with_coarse_seek(self: Self, coarse_seek: bool) -> Self` - Enables or disables coarse seeking. This is disabled by default.
- `fn with_gapless(self: Self, gapless: bool) -> Self` - Enables or disables gapless playback. This is enabled by default.
- `fn with_hint(self: Self, hint: &str) -> Self` - Sets a format hint for the decoder.
- `fn with_mime_type(self: Self, mime_type: &str) -> Self` - Sets a mime type hint for the decoder.
- `fn with_seekable(self: Self, is_seekable: bool) -> Self` - Configure whether the data supports random access seeking. Without this,
- `fn build(self: Self) -> Result<Decoder<R>, DecoderError>` - Creates a new decoder with previously configured settings.
- `fn build_looped(self: Self) -> Result<LoopedDecoder<R>, DecoderError>` - Creates a new looped decoder with previously configured settings.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## rodio::decoder::builder::Settings

*Struct*

Audio decoder configuration settings.
Support for these settings depends on the underlying decoder implementation.
Currently, settings are only used by the Symphonia decoder.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



