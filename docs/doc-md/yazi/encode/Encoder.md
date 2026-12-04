**yazi > encode > Encoder**

# Module: encode::Encoder

## Contents

**Functions**

- [`boxed`](#boxed) - Creates a new deflate encoder on the heap.
- [`new`](#new) - Creates a new deflate encoder. Note that creating an encoder with this
- [`set_format`](#set_format) - Sets the format of the output bitstream for the next usage of the
- [`set_level`](#set_level) - Sets the compression level for the next usage of the encoder.
- [`set_strategy`](#set_strategy) - Sets the compression strategy for the next usage of the encoder.
- [`stream`](#stream) - Creates an encoder stream that will write into the specified writer.
- [`stream_into_buf`](#stream_into_buf) - Creates an encoder stream that will write into the specified buffer.
- [`stream_into_vec`](#stream_into_vec) - Creates an encoder stream that will write into the specified vector.

---

## yazi::encode::Encoder::boxed

*Function*

Creates a new deflate encoder on the heap.

```rust
fn boxed() -> Box<Self>
```



## yazi::encode::Encoder::new

*Function*

Creates a new deflate encoder. Note that creating an encoder with this
method allocates a large (200-300k) chunk of data on the stack and is
likely to cause an overflow if not carefully managed. See the [`boxed()`]
constructor for a safer method that allocates on the heap.

[`boxed()`]: Self::boxed

```rust
fn new() -> Self
```



## yazi::encode::Encoder::set_format

*Function*

Sets the format of the output bitstream for the next usage of the
encoder.

```rust
fn set_format(self: & mut Self, format: Format)
```



## yazi::encode::Encoder::set_level

*Function*

Sets the compression level for the next usage of the encoder.

```rust
fn set_level(self: & mut Self, level: CompressionLevel)
```



## yazi::encode::Encoder::set_strategy

*Function*

Sets the compression strategy for the next usage of the encoder.

```rust
fn set_strategy(self: & mut Self, strategy: CompressionStrategy)
```



## yazi::encode::Encoder::stream

*Function*

Creates an encoder stream that will write into the specified writer.

```rust
fn stream<'a, W>(self: &'a  mut Self, writer: &'a  mut W) -> EncoderStream<'a, impl Trait>
```



## yazi::encode::Encoder::stream_into_buf

*Function*

Creates an encoder stream that will write into the specified buffer.
The stream will generate an overflow error if the buffer is not large
enough to contain the compressed data.

```rust
fn stream_into_buf<'a>(self: &'a  mut Self, buf: &'a  mut [u8]) -> EncoderStream<'a, impl Trait>
```



## yazi::encode::Encoder::stream_into_vec

*Function*

Creates an encoder stream that will write into the specified vector.
The resulting stream will not clear the vector but will instead append
the compressed data.   

```rust
fn stream_into_vec<'a>(self: &'a  mut Self, vec: &'a  mut Vec<u8>) -> EncoderStream<'a, impl Trait>
```



