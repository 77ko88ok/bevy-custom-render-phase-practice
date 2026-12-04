**flate2 > deflate > read > DeflateDecoder**

# Module: deflate::read::DeflateDecoder

## Contents

**Functions**

- [`reset`](#reset) - Resets the state of this decoder entirely, swapping out the input

---

## flate2::deflate::read::DeflateDecoder::reset

*Function*

Resets the state of this decoder entirely, swapping out the input
stream for another.

This will reset the internal state of this decoder and replace the
input stream with the one provided, returning the previous input
stream. Future data read from this decoder will be the decompressed
version of `r`'s data.

Note that there may be currently buffered data when this function is
called, and in that case the buffered data is discarded.

```rust
fn reset(self: & mut Self, r: R) -> R
```



