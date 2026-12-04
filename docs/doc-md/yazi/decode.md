**yazi > decode**

# Module: decode

## Contents

**Structs**

- [`Decoder`](#decoder) - Stateful context for decompression.
- [`DecoderStream`](#decoderstream) - Decompression stream combining a decoder context with an output.

**Functions**

- [`decompress`](#decompress) - Decompresses a buffer of the specified format into a vector.

---

## yazi::decode::Decoder

*Struct*

Stateful context for decompression.

See the crate level [decompression](index.html#decompression) section
for detailed usage.

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Creates a new deflate decoder.
- `fn boxed() -> Box<Self>` - Creates a new deflate decoder on the heap.
- `fn set_format(self: & mut Self, format: Format)` - Sets the expected format of the input data for the next usage of the
- `fn stream<'a, W>(self: &'a  mut Self, writer: &'a  mut W) -> DecoderStream<'a, impl Trait>` - Creates a decoder stream that will write into the specified writer.
- `fn stream_into_vec<'a>(self: &'a  mut Self, vec: &'a  mut Vec<u8>) -> DecoderStream<'a, impl Trait>` - Creates a decoder stream that will write into the specified vector.
- `fn stream_into_buf<'a>(self: &'a  mut Self, buf: &'a  mut [u8]) -> DecoderStream<'a, impl Trait>` - Creates a decoder stream that will write into the specified buffer. The



## yazi::decode::DecoderStream

*Struct*

Decompression stream combining a decoder context with an output.

See the crate level [decompression](index.html#decompression) section
for detailed usage.

**Generic Parameters:**
- 'a
- S

**Methods:**

- `fn write(self: & mut Self, buf: &[u8]) -> Result<(), Error>` - Writes the specified buffer to the stream, producing decompressed data
- `fn decompressed_size(self: &Self) -> u64` - Returns the number of decompressed bytes that have been written to the
- `fn finish(self: Self) -> Result<(u64, Option<u32>), Error>` - Consumes the stream, flushing any input that may be buffered. Returns

**Trait Implementations:**

- **Write**
  - `fn write(self: & mut Self, buf: &[u8]) -> io::Result<usize>`
  - `fn flush(self: & mut Self) -> io::Result<()>`
- **Drop**
  - `fn drop(self: & mut Self)`



## yazi::decode::decompress

*Function*

Decompresses a buffer of the specified format into a vector.

On success, returns a vector containing the decompressed data and
optionally an Adler-32 checksum if the source data was zlib
encoded.

```rust
fn decompress(buf: &[u8], format: super::Format) -> Result<(alloc::vec::Vec<u8>, Option<u32>), super::Error>
```



