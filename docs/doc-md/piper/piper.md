**piper**

# Module: piper

## Contents

**Structs**

- [`Reader`](#reader) - The reading side of a pipe.
- [`Writer`](#writer) - The writing side of a pipe.

**Functions**

- [`pipe`](#pipe) - Creates a bounded single-producer single-consumer pipe.

---

## piper::Reader

*Struct*

The reading side of a pipe.

This type is created by the [`pipe`] function. See its documentation for more details.

**Methods:**

- `fn len(self: &Self) -> usize` - Gets the total length of the data in the pipe.
- `fn is_empty(self: &Self) -> bool` - Tell whether or not the pipe is empty.
- `fn capacity(self: &Self) -> usize` - Gets the total capacity of the pipe.
- `fn is_full(self: &Self) -> bool` - Tell whether or not the pipe is full.
- `fn is_closed(self: &Self) -> bool` - Tell whether or not the pipe is closed.
- `fn poll_drain<impl Write>(self: & mut Self, cx: & mut Context, dest: impl Trait) -> Poll<io::Result<usize>>` - Reads bytes from this reader and writes into blocking `dest`.
- `fn poll_drain_bytes(self: & mut Self, cx: & mut Context, dest: & mut [u8]) -> Poll<usize>` - Reads bytes from this reader.
- `fn poll(self: & mut Self, cx: & mut Context) -> Poll<bool>` - Poll for data to become available in the pipe or the write side to be closed.
- `fn peek_buf(self: &Self) -> &[u8]` - Return the contents of the internal buffer that are available immediately.
- `fn consume(self: & mut Self, amt: usize)` - Consume `amt` bytes from the pipe.
- `fn try_drain(self: & mut Self, dest: & mut [u8]) -> usize` - Tries to read bytes from this reader.

**Trait Implementations:**

- **AsyncBufRead**
  - `fn poll_fill_buf(self: Pin<& mut Self>, cx: & mut Context) -> Poll<io::Result<&[u8]>>`
  - `fn consume(self: Pin<& mut Self>, amt: usize)`
- **Drop**
  - `fn drop(self: & mut Self)`
- **AsyncRead**
  - `fn poll_read(self: Pin<& mut Self>, cx: & mut Context, buf: & mut [u8]) -> Poll<io::Result<usize>>`



## piper::Writer

*Struct*

The writing side of a pipe.

This type is created by the [`pipe`] function. See its documentation for more details.

**Methods:**

- `fn len(self: &Self) -> usize` - Gets the total length of the data in the pipe.
- `fn is_empty(self: &Self) -> bool` - Tell whether or not the pipe is empty.
- `fn capacity(self: &Self) -> usize` - Gets the total capacity of the pipe.
- `fn is_full(self: &Self) -> bool` - Tell whether or not the pipe is full.
- `fn is_closed(self: &Self) -> bool` - Tell whether or not the pipe is closed.
- `fn poll_fill<impl Read>(self: & mut Self, cx: & mut Context, src: impl Trait) -> Poll<io::Result<usize>>` - Reads bytes from blocking `src` and writes into this writer.
- `fn poll_fill_bytes(self: & mut Self, cx: & mut Context, bytes: &[u8]) -> Poll<usize>` - Writes bytes into this writer.
- `fn try_fill(self: & mut Self, dest: &[u8]) -> usize` - Tries to write bytes to this writer.
- `fn poll(self: & mut Self, cx: & mut Context) -> Poll<bool>` - Poll for available space in the pipe or the read side to be closed.
- `fn write_buf(self: & mut Self, max: usize) -> & mut [u8]` - Get a mutable slice of the pipe's internal buffer that can be written to.
- `fn produced(self: & mut Self, n: usize)` - Notify the pipe that `n` bytes have been written to the buffer returned by `write_buf()`.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **AsyncWrite**
  - `fn poll_write(self: Pin<& mut Self>, cx: & mut Context, buf: &[u8]) -> Poll<io::Result<usize>>`
  - `fn poll_flush(self: Pin<& mut Self>, _cx: & mut Context) -> Poll<io::Result<()>>`
  - `fn poll_close(self: Pin<& mut Self>, _cx: & mut Context) -> Poll<io::Result<()>>`



## piper::pipe

*Function*

Creates a bounded single-producer single-consumer pipe.

A pipe is a ring buffer of `cap` bytes that can be asynchronously read from and written to.

See the [crate-level documentation](index.html) for more details.

# Panics

This function panics if `cap` is 0 or if `cap * 2` overflows a `usize`.

```rust
fn pipe(cap: usize) -> (Reader, Writer)
```



