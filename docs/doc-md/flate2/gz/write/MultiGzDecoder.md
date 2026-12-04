**flate2 > gz > write > MultiGzDecoder**

# Module: gz::write::MultiGzDecoder

## Contents

**Functions**

- [`finish`](#finish) - Consumes this decoder, flushing the output stream.
- [`get_mut`](#get_mut) - Acquires a mutable reference to the underlying writer.

---

## flate2::gz::write::MultiGzDecoder::finish

*Function*

Consumes this decoder, flushing the output stream.

This will flush the underlying data stream and then return the contained
writer if the flush succeeded.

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



## flate2::gz::write::MultiGzDecoder::get_mut

*Function*

Acquires a mutable reference to the underlying writer.

The underlying writer may be mutated or replaced as long as this
preserves the bytes and ordering of the logical output stream.
Concatenate output from each writer to reconstruct the complete stream.

Replacing the writer does not require [`flush`](Write::flush). Call it
first to write all decompressed output currently available to the
current writer. This is useful before applying [`std::mem::take`] to
[`get_mut`](Self::get_mut) when forwarding output incrementally.

To start a new stream, call [`finish`](Self::finish) and create a new
decoder; replacing the writer does not reset it.

```rust
fn get_mut(self: & mut Self) -> & mut W
```



