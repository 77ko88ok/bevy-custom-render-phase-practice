**flate2 > mem > Compress**

# Module: mem::Compress

## Contents

**Functions**

- [`compress`](#compress) - Compresses the input data into the output, consuming only as much

---

## flate2::mem::Compress::compress

*Function*

Compresses the input data into the output, consuming only as much
input as needed and writing as much output as possible.

The flush option can be any of the available `FlushCompress` parameters.

To learn how much data was consumed or how much output was produced, use
the `total_in` and `total_out` functions before/after this is called.

```rust
fn compress(self: & mut Self, input: &[u8], output: & mut [u8], flush: FlushCompress) -> Result<Status, CompressError>
```



