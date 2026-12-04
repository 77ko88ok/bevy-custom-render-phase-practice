**flate2 > gz > bufread > GzDecoder**

# Module: gz::bufread::GzDecoder

## Contents

**Functions**

- [`reset`](#reset) - Resets the state of this decoder entirely, swapping out the input

---

## flate2::gz::bufread::GzDecoder::reset

*Function*

Resets the state of this decoder entirely, swapping out the input
stream for another.

This will reset the internal state of this decoder and replace the
input stream with the one provided, returning the previous input
stream. Future data read from this decoder will be the decompressed
version of `r`'s data.

```rust
fn reset(self: & mut Self, r: R) -> R
```



