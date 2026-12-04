**fdeflate > compress**

# Module: compress

## Contents

**Structs**

- [`Compressor`](#compressor) - Compressor that produces fdeflate compressed streams.
- [`StoredOnlyCompressor`](#storedonlycompressor) - Compressor that only writes the stored blocks.

**Functions**

- [`compress_to_vec`](#compress_to_vec) - Compresses the given data.

---

## fdeflate::compress::Compressor

*Struct*

Compressor that produces fdeflate compressed streams.

**Generic Parameters:**
- W

**Methods:**

- `fn new(writer: W) -> io::Result<Self>` - Create a new Compressor.
- `fn write_data(self: & mut Self, data: &[u8]) -> io::Result<()>` - Write data to the compressor.
- `fn finish(self: Self) -> io::Result<W>` - Write the remainder of the stream and return the inner writer.



## fdeflate::compress::StoredOnlyCompressor

*Struct*

Compressor that only writes the stored blocks.

This is useful for writing files that are not compressed, but still need to be wrapped in a
zlib stream.

**Generic Parameters:**
- W

**Methods:**

- `fn new(writer: W) -> io::Result<Self>` - Creates a new `StoredOnlyCompressor` that writes to the given writer.
- `fn write_data(self: & mut Self, data: &[u8]) -> io::Result<()>` - Writes the given data to the underlying writer.
- `fn finish(self: Self) -> io::Result<W>` - Finish writing the final block and return the underlying writer.
- `fn compressed_size(raw_size: usize) -> usize` - Return the number of bytes that will be written to the output stream



## fdeflate::compress::compress_to_vec

*Function*

Compresses the given data.

```rust
fn compress_to_vec(input: &[u8]) -> Vec<u8>
```



