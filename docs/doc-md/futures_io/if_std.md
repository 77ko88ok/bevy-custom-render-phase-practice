**futures_io > if_std**

# Module: if_std

## Contents

**Traits**

- [`AsyncBufRead`](#asyncbufread) - Read bytes asynchronously.
- [`AsyncRead`](#asyncread) - Read bytes asynchronously.
- [`AsyncSeek`](#asyncseek) - Seek bytes asynchronously.
- [`AsyncWrite`](#asyncwrite) - Write bytes asynchronously.

---

## futures_io::if_std::AsyncBufRead

*Trait*

Read bytes asynchronously.

This trait is analogous to the `std::io::BufRead` trait, but integrates
with the asynchronous task system. In particular, the `poll_fill_buf`
method, unlike `BufRead::fill_buf`, will automatically queue the current task
for wakeup and return if data is not yet available, rather than blocking
the calling thread.

**Methods:**

- `poll_fill_buf`: Attempt to return the contents of the internal buffer, filling it with more data
- `consume`: Tells this buffer that `amt` bytes have been consumed from the buffer,



## futures_io::if_std::AsyncRead

*Trait*

Read bytes asynchronously.

This trait is analogous to the `std::io::Read` trait, but integrates
with the asynchronous task system. In particular, the `poll_read`
method, unlike `Read::read`, will automatically queue the current task
for wakeup and return if data is not yet available, rather than blocking
the calling thread.

**Methods:**

- `poll_read`: Attempt to read from the `AsyncRead` into `buf`.
- `poll_read_vectored`: Attempt to read from the `AsyncRead` into `bufs` using vectored



## futures_io::if_std::AsyncSeek

*Trait*

Seek bytes asynchronously.

This trait is analogous to the `std::io::Seek` trait, but integrates
with the asynchronous task system. In particular, the `poll_seek`
method, unlike `Seek::seek`, will automatically queue the current task
for wakeup and return if data is not yet available, rather than blocking
the calling thread.

**Methods:**

- `poll_seek`: Attempt to seek to an offset, in bytes, in a stream.



## futures_io::if_std::AsyncWrite

*Trait*

Write bytes asynchronously.

This trait is analogous to the `std::io::Write` trait, but integrates
with the asynchronous task system. In particular, the `poll_write`
method, unlike `Write::write`, will automatically queue the current task
for wakeup and return if the writer cannot take more data, rather than blocking
the calling thread.

**Methods:**

- `poll_write`: Attempt to write bytes from `buf` into the object.
- `poll_write_vectored`: Attempt to write bytes from `bufs` into the object using vectored
- `poll_flush`: Attempt to flush the object, ensuring that any buffered data reach
- `poll_close`: Attempt to close the object.



