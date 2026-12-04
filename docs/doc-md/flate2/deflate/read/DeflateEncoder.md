**flate2 > deflate > read > DeflateEncoder**

# Module: deflate::read::DeflateEncoder

## Contents

**Functions**

- [`reset`](#reset) - Resets the state of this encoder entirely, swapping out the input

---

## flate2::deflate::read::DeflateEncoder::reset

*Function*

Resets the state of this encoder entirely, swapping out the input
stream for another.

This function will reset the internal state of this encoder and replace
the input stream with the one provided, returning the previous input
stream. Future data read from this encoder will be the compressed
version of `r`'s data.

Note that there may be currently buffered data when this function is
called, and in that case the buffered data is discarded.

```rust
fn reset(self: & mut Self, r: R) -> R
```



