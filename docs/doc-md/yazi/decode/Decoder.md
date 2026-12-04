**yazi > decode > Decoder**

# Module: decode::Decoder

## Contents

**Functions**

- [`boxed`](#boxed) - Creates a new deflate decoder on the heap.
- [`new`](#new) - Creates a new deflate decoder.
- [`set_format`](#set_format) - Sets the expected format of the input data for the next usage of the
- [`stream`](#stream) - Creates a decoder stream that will write into the specified writer.
- [`stream_into_buf`](#stream_into_buf) - Creates a decoder stream that will write into the specified buffer. The
- [`stream_into_vec`](#stream_into_vec) - Creates a decoder stream that will write into the specified vector.

---

## yazi::decode::Decoder::boxed

*Function*

Creates a new deflate decoder on the heap.

```rust
fn boxed() -> Box<Self>
```



## yazi::decode::Decoder::new

*Function*

Creates a new deflate decoder.

```rust
fn new() -> Self
```



## yazi::decode::Decoder::set_format

*Function*

Sets the expected format of the input data for the next usage of the
decoder.

```rust
fn set_format(self: & mut Self, format: Format)
```



## yazi::decode::Decoder::stream

*Function*

Creates a decoder stream that will write into the specified writer.

```rust
fn stream<'a, W>(self: &'a  mut Self, writer: &'a  mut W) -> DecoderStream<'a, impl Trait>
```



## yazi::decode::Decoder::stream_into_buf

*Function*

Creates a decoder stream that will write into the specified buffer. The
stream will generate an overflow error if the buffer is not large enough
to contain the decompressed data.

```rust
fn stream_into_buf<'a>(self: &'a  mut Self, buf: &'a  mut [u8]) -> DecoderStream<'a, impl Trait>
```



## yazi::decode::Decoder::stream_into_vec

*Function*

Creates a decoder stream that will write into the specified vector.
The resulting stream will not clear the vector but will instead append
the decompressed data.     

```rust
fn stream_into_vec<'a>(self: &'a  mut Self, vec: &'a  mut Vec<u8>) -> DecoderStream<'a, impl Trait>
```



