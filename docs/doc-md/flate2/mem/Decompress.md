**flate2 > mem > Decompress**

# Module: mem::Decompress

## Contents

**Functions**

- [`decompress`](#decompress) - Decompresses the input data into the output, consuming only as much

---

## flate2::mem::Decompress::decompress

*Function*

Decompresses the input data into the output, consuming only as much
input as needed and writing as much output as possible.

The flush option can be any of the available `FlushDecompress` parameters.

If the first call passes `FlushDecompress::Finish` it is assumed that
the input and output buffers are both sized large enough to decompress
the entire stream in a single call.

A flush value of `FlushDecompress::Finish` indicates that there are no
more source bytes available beside what's already in the input buffer,
and the output buffer is large enough to hold the rest of the
decompressed data.

To learn how much data was consumed or how much output was produced, use
the `total_in` and `total_out` functions before/after this is called.

# Errors

If the input data to this instance of `Decompress` is not a valid
zlib/deflate stream then this function may return an instance of
`DecompressError` to indicate that the stream of input bytes is corrupted.

```rust
fn decompress(self: & mut Self, input: &[u8], output: & mut [u8], flush: FlushDecompress) -> Result<Status, DecompressError>
```



