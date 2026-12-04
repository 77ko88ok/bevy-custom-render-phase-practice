**yazi > encode**

# Module: encode

## Contents

**Structs**

- [`Encoder`](#encoder) - Stateful context for compression.
- [`EncoderStream`](#encoderstream) - Compression stream combining an encoder context with an output.

**Enums**

- [`CompressionLevel`](#compressionlevel) - The level of compression-- a compromise between speed and size.
- [`CompressionStrategy`](#compressionstrategy) - Selects between various specialized compressor modes.

**Functions**

- [`compress`](#compress) - Compresses a buffer into a vector with the specified format and

---

## yazi::encode::CompressionLevel

*Enum*

The level of compression-- a compromise between speed and size.

**Variants:**
- `None` - No compression. Outputs raw blocks.
- `BestSpeed` - Fast compression.
- `Default` - Compromise between speed and size.
- `BestSize` - Slower compression for smaller size.
- `Specific(u8)` - A specific compression level from 1-10.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## yazi::encode::CompressionStrategy

*Enum*

Selects between various specialized compressor modes.

**Variants:**
- `Default` - Let it do its thing.
- `RLE` - Run-length encoding only.
- `Filtered` - Ignore matches fewer than 5 bytes.
- `Static` - Static blocks only.
- `Huffman` - Huffman encoding only.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## yazi::encode::Encoder

*Struct*

Stateful context for compression.

See the crate level [compression](index.html#compression) section
for detailed usage.

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Creates a new deflate encoder. Note that creating an encoder with this
- `fn boxed() -> Box<Self>` - Creates a new deflate encoder on the heap.
- `fn set_format(self: & mut Self, format: Format)` - Sets the format of the output bitstream for the next usage of the
- `fn set_level(self: & mut Self, level: CompressionLevel)` - Sets the compression level for the next usage of the encoder.
- `fn set_strategy(self: & mut Self, strategy: CompressionStrategy)` - Sets the compression strategy for the next usage of the encoder.
- `fn stream<'a, W>(self: &'a  mut Self, writer: &'a  mut W) -> EncoderStream<'a, impl Trait>` - Creates an encoder stream that will write into the specified writer.
- `fn stream_into_vec<'a>(self: &'a  mut Self, vec: &'a  mut Vec<u8>) -> EncoderStream<'a, impl Trait>` - Creates an encoder stream that will write into the specified vector.
- `fn stream_into_buf<'a>(self: &'a  mut Self, buf: &'a  mut [u8]) -> EncoderStream<'a, impl Trait>` - Creates an encoder stream that will write into the specified buffer.



## yazi::encode::EncoderStream

*Struct*

Compression stream combining an encoder context with an output.

See the crate level [compression](index.html#compression) section
for detailed usage.

**Generic Parameters:**
- 'a
- S

**Methods:**

- `fn write(self: & mut Self, buf: &[u8]) -> Result<(), Error>` - Writes the specified buffer to the stream, producing compressed data
- `fn compressed_size(self: &Self) -> u64` - Returns the number of compressed bytes that have been written to the
- `fn finish(self: Self) -> Result<u64, Error>` - Consumes the stream, flushing any input that may be buffered and any

**Trait Implementations:**

- **Write**
  - `fn write(self: & mut Self, buf: &[u8]) -> io::Result<usize>`
  - `fn flush(self: & mut Self) -> io::Result<()>`
- **Drop**
  - `fn drop(self: & mut Self)`



## yazi::encode::compress

*Function*

Compresses a buffer into a vector with the specified format and
compression level.

```rust
fn compress(buf: &[u8], format: super::Format, level: CompressionLevel) -> Result<alloc::vec::Vec<u8>, super::Error>
```



