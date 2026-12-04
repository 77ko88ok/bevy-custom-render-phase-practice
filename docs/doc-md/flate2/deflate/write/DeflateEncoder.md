**flate2 > deflate > write > DeflateEncoder**

# Module: deflate::write::DeflateEncoder

## Contents

**Functions**

- [`get_mut`](#get_mut) - Acquires a mutable reference to the underlying writer.
- [`reset`](#reset) - Resets the state of this encoder entirely, swapping out the output

---

## flate2::deflate::write::DeflateEncoder::get_mut

*Function*

Acquires a mutable reference to the underlying writer.

The underlying writer may be mutated or replaced as long as this
preserves the bytes and ordering of the logical output stream.
Concatenate output from each writer to reconstruct the complete stream.

Replacing the writer does not require [`flush`](Write::flush). Call it
first when all input accepted so far must be decodable without output
from later writes. This inserts a sync-flush point and changes the output
bitstream. This is useful before applying [`std::mem::take`] to
[`get_mut`](Self::get_mut) when forwarding the stream incrementally.

To start a new stream, use [`reset`](Self::reset); replacing the writer
does not reset this encoder.

```rust
fn get_mut(self: & mut Self) -> & mut W
```



## flate2::deflate::write::DeflateEncoder::reset

*Function*

Resets the state of this encoder entirely, swapping out the output
stream for another.

This function will finish encoding the current stream into the current
output stream before swapping out the two output streams. If the stream
cannot be finished an error is returned.

After the current stream has been finished, this will reset the internal
state of this encoder and replace the output stream with the one
provided, returning the previous output stream. Future data written to
this encoder will be the compressed into the stream `w` provided.

# Errors

This function will perform I/O to complete this stream, and any I/O
errors which occur will be returned from this function.

```rust
fn reset(self: & mut Self, w: W) -> io::Result<W>
```



