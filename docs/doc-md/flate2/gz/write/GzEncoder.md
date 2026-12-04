**flate2 > gz > write > GzEncoder**

# Module: gz::write::GzEncoder

## Contents

**Functions**

- [`finish`](#finish) - Finish encoding this stream, returning the underlying writer once the
- [`get_mut`](#get_mut) - Acquires a mutable reference to the underlying writer.

---

## flate2::gz::write::GzEncoder::finish

*Function*

Finish encoding this stream, returning the underlying writer once the
encoding is done.

Note that this function may not be suitable to call in a situation where
the underlying stream is an asynchronous I/O stream. To finish a stream
the `try_finish` (or `shutdown`) method should be used instead. To
re-acquire ownership of a stream it is safe to call this method after
`try_finish` or `shutdown` has returned `Ok`.

# Errors

This function will perform I/O to complete this stream, and any I/O
errors which occur will be returned from this function.

```rust
fn finish(self: Self) -> io::Result<W>
```



## flate2::gz::write::GzEncoder::get_mut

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

To start a new stream, call [`finish`](Self::finish) and create a new
encoder; replacing the writer does not reset it.

```rust
fn get_mut(self: & mut Self) -> & mut W
```



