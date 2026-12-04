**yazi > decode > DecoderStream**

# Module: decode::DecoderStream

## Contents

**Functions**

- [`finish`](#finish) - Consumes the stream, flushing any input that may be buffered. Returns
- [`write`](#write) - Writes the specified buffer to the stream, producing decompressed data

---

## yazi::decode::DecoderStream::finish

*Function*

Consumes the stream, flushing any input that may be buffered. Returns
the total number of decompressed bytes written to the output and an
optional checksum if the stream was zlib encoded.

```rust
fn finish(self: Self) -> Result<(u64, Option<u32>), Error>
```



## yazi::decode::DecoderStream::write

*Function*

Writes the specified buffer to the stream, producing decompressed data
in the output.

```rust
fn write(self: & mut Self, buf: &[u8]) -> Result<(), Error>
```



