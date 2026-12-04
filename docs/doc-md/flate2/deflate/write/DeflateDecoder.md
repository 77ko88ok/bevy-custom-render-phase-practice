**flate2 > deflate > write > DeflateDecoder**

# Module: deflate::write::DeflateDecoder

## Contents

**Functions**

- [`get_mut`](#get_mut) - Acquires a mutable reference to the underlying writer.
- [`reset`](#reset) - Resets the state of this decoder entirely, swapping out the output

---

## flate2::deflate::write::DeflateDecoder::get_mut

*Function*

Acquires a mutable reference to the underlying writer.

The underlying writer may be mutated or replaced as long as this
preserves the bytes and ordering of the logical output stream.
Concatenate output from each writer to reconstruct the complete stream.

Replacing the writer does not require [`flush`](Write::flush). Call it
first to write all decompressed output currently available to the
current writer. This is useful before applying [`std::mem::take`] to
[`get_mut`](Self::get_mut) when forwarding output incrementally.

To start a new stream, use [`reset`](Self::reset); replacing the writer
does not reset this decoder.

```rust
fn get_mut(self: & mut Self) -> & mut W
```



## flate2::deflate::write::DeflateDecoder::reset

*Function*

Resets the state of this decoder entirely, swapping out the output
stream for another.

Any pending output will be written to the current output stream before
swapping out the two output streams.

This will then reset the internal state of this decoder and replace the
output stream with the one provided, returning the previous output
stream. Future data written to this decoder will be decompressed into
the output stream `w`.

# Errors

This function will perform I/O to write any pending output, and if that
I/O returns an error then that will be returned from this function.

```rust
fn reset(self: & mut Self, w: W) -> io::Result<W>
```



