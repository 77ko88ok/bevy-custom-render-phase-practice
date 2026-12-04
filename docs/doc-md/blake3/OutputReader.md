**blake3 > OutputReader**

# Module: OutputReader

## Contents

**Functions**

- [`fill`](#fill) - Fill a buffer with output bytes and advance the position of the

---

## blake3::OutputReader::fill

*Function*

Fill a buffer with output bytes and advance the position of the
`OutputReader`. This is equivalent to [`Read::read`], except that it
doesn't return a `Result`. Both methods always fill the entire buffer.

Note that `OutputReader` doesn't buffer output bytes internally, so
calling `fill` repeatedly with a short-length or odd-length slice will
end up performing the same compression multiple times. If you're
reading output in a loop, prefer a slice length that's a multiple of
[`BLOCK_LEN`] (64 bytes).

The maximum output size of BLAKE3 is 2<sup>64</sup>-1 bytes. If you try
to extract more than that, for example by seeking near the end and
reading further, the behavior is unspecified.

[`Read::read`]: #method.read

```rust
fn fill(self: & mut Self, buf: & mut [u8])
```



