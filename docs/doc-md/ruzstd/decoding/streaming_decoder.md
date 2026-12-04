**ruzstd > decoding > streaming_decoder**

# Module: decoding::streaming_decoder

## Contents

**Structs**

- [`StreamingDecoder`](#streamingdecoder) - High level Zstandard frame decoder that can be used to decompress a given Zstandard frame.

---

## ruzstd::decoding::streaming_decoder::StreamingDecoder

*Struct*

High level Zstandard frame decoder that can be used to decompress a given Zstandard frame.

This decoder implements `io::Read`, so you can interact with it by calling
`io::Read::read_to_end` / `io::Read::read_exact` or passing this to another library / module as a source for the decoded content

If you need more control over how decompression takes place, you can use
the lower level [FrameDecoder], which allows for greater control over how
decompression takes place but the implementor must call
[FrameDecoder::decode_blocks] repeatedly to decode the entire frame.

## Caveat
[StreamingDecoder] expects the underlying stream to only contain a single frame,
yet the specification states that a single archive may contain multiple frames.

To decode all the frames in a finite stream, the calling code needs to recreate
the instance of the decoder and handle
[crate::decoding::errors::ReadFrameHeaderError::SkipFrame]
errors by skipping forward the `length` amount of bytes, see <https://github.com/KillingSpark/zstd-rs/issues/57>

```no_run
// `read_to_end` is not implemented by the no_std implementation.
#[cfg(feature = "std")]
{
    use std::fs::File;
    use std::io::Read;
    use ruzstd::decoding::StreamingDecoder;

    // Read a Zstandard archive from the filesystem then decompress it into a vec.
    let mut f: File = todo!("Read a .zstd archive from somewhere");
    let mut decoder = StreamingDecoder::new(f).unwrap();
    let mut result = Vec::new();
    Read::read_to_end(&mut decoder, &mut result).unwrap();
}
```

**Generic Parameters:**
- READ
- DEC

**Fields:**
- `decoder: DEC`

**Methods:**

- `fn get_ref(self: &Self) -> &READ` - Gets a reference to the underlying reader.
- `fn get_mut(self: & mut Self) -> & mut READ` - Gets a mutable reference to the underlying reader.
- `fn into_inner(self: Self) -> READ` - Destructures this object into the inner reader.
- `fn into_parts(self: Self) -> (READ, DEC)` - Destructures this object into both the inner reader and [FrameDecoder].
- `fn into_frame_decoder(self: Self) -> DEC` - Destructures this object into the inner [FrameDecoder].
- `fn new_with_decoder(source: READ, decoder: DEC) -> Result<StreamingDecoder<READ, DEC>, FrameDecoderError>`
- `fn new(source: READ) -> Result<StreamingDecoder<READ, FrameDecoder>, FrameDecoderError>`
- `fn new_with_max_window_size(source: READ, max_window_size: u64) -> Result<StreamingDecoder<READ, FrameDecoder>, FrameDecoderError>` - Like [StreamingDecoder::new], but first raises the wrapped decoder's

**Trait Implementations:**

- **Read**
  - `fn read(self: & mut Self, buf: & mut [u8]) -> Result<usize, Error>`



