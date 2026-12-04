**flate2 > deflate > bufread > DeflateEncoder**

# Module: deflate::bufread::DeflateEncoder

## Contents

**Functions**

- [`reset`](#reset) - Resets the state of this encoder entirely, swapping out the input

---

## flate2::deflate::bufread::DeflateEncoder::reset

*Function*

Resets the state of this encoder entirely, swapping out the input
stream for another.

This function will reset the internal state of this encoder and replace
the input stream with the one provided, returning the previous input
stream. Future data read from this encoder will be the compressed
version of `r`'s data.

```rust
fn reset(self: & mut Self, r: R) -> R
```



