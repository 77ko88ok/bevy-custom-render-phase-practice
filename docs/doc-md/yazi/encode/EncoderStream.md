**yazi > encode > EncoderStream**

# Module: encode::EncoderStream

## Contents

**Functions**

- [`finish`](#finish) - Consumes the stream, flushing any input that may be buffered and any
- [`write`](#write) - Writes the specified buffer to the stream, producing compressed data

---

## yazi::encode::EncoderStream::finish

*Function*

Consumes the stream, flushing any input that may be buffered and any
remaining output. Returns the total number of compressed bytes written
to the output.

```rust
fn finish(self: Self) -> Result<u64, Error>
```



## yazi::encode::EncoderStream::write

*Function*

Writes the specified buffer to the stream, producing compressed data
in the output.

```rust
fn write(self: & mut Self, buf: &[u8]) -> Result<(), Error>
```



