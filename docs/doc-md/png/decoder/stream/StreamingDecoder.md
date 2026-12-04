**png > decoder > stream > StreamingDecoder**

# Module: decoder::stream::StreamingDecoder

## Contents

**Functions**

- [`set_ignore_adler32`](#set_ignore_adler32) - Set whether to compute and verify the Adler-32 checksum during
- [`update`](#update) - Low level StreamingDecoder interface.

---

## png::decoder::stream::StreamingDecoder::set_ignore_adler32

*Function*

Set whether to compute and verify the Adler-32 checksum during
decompression. Return `true` if the flag was successfully set.

The decoder defaults to `true`.

This flag cannot be modified after decompression has started until the
[`StreamingDecoder`] is reset.

```rust
fn set_ignore_adler32(self: & mut Self, ignore_adler32: bool) -> bool
```



## png::decoder::stream::StreamingDecoder::update

*Function*

Low level StreamingDecoder interface.

Allows to stream partial data to the encoder. Returns a tuple containing the bytes that have
been consumed from the input buffer and the current decoding result. If the decoded chunk
was an image data chunk, it also appends the read data to `image_data`.

```rust
fn update(self: & mut Self, buf: &[u8], image_data: Option<& mut UnfilterBuf>) -> Result<(usize, Decoded), DecodingError>
```



