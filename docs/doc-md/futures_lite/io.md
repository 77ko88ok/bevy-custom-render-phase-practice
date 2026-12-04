**futures_lite > io**

# Module: io

## Contents

**Structs**

- [`AssertAsync`](#assertasync) - Asserts that a type implementing [`std::io`] traits can be used as an async type.
- [`AsyncAsSync`](#asyncassync) - A wrapper around a type that implements `AsyncRead` or `AsyncWrite` that converts `Pending`
- [`BlockOn`](#blockon) - Blocks on all async I/O operations and implements [`std::io`] traits.
- [`BufReader`](#bufreader) - Adds buffering to a reader.
- [`BufWriter`](#bufwriter) - Adds buffering to a writer.
- [`Bytes`](#bytes) - Reader for the [`AsyncReadExt::bytes()`] method.
- [`Chain`](#chain) - Reader for the [`AsyncReadExt::chain()`] method.
- [`CloseFuture`](#closefuture) - Future for the [`AsyncWriteExt::close()`] method.
- [`Cursor`](#cursor) - Gives an in-memory buffer a cursor for reading and writing.
- [`Empty`](#empty) - Reader for the [`empty()`] function.
- [`FillBuf`](#fillbuf) - Future for the [`AsyncBufReadExt::fill_buf()`] method.
- [`FlushFuture`](#flushfuture) - Future for the [`AsyncWriteExt::flush()`] method.
- [`Lines`](#lines) - Stream for the [`AsyncBufReadExt::lines()`] method.
- [`ReadExactFuture`](#readexactfuture) - Future for the [`AsyncReadExt::read_exact()`] method.
- [`ReadFuture`](#readfuture) - Future for the [`AsyncReadExt::read()`] method.
- [`ReadHalf`](#readhalf) - The read half returned by [`split()`].
- [`ReadLineFuture`](#readlinefuture) - Future for the [`AsyncBufReadExt::read_line()`] method.
- [`ReadToEndFuture`](#readtoendfuture) - Future for the [`AsyncReadExt::read_to_end()`] method.
- [`ReadToStringFuture`](#readtostringfuture) - Future for the [`AsyncReadExt::read_to_string()`] method.
- [`ReadUntilFuture`](#readuntilfuture) - Future for the [`AsyncBufReadExt::read_until()`] method.
- [`ReadVectoredFuture`](#readvectoredfuture) - Future for the [`AsyncReadExt::read_vectored()`] method.
- [`Repeat`](#repeat) - Reader for the [`repeat()`] function.
- [`SeekFuture`](#seekfuture) - Future for the [`AsyncSeekExt::seek()`] method.
- [`Sink`](#sink) - Writer for the [`sink()`] function.
- [`Split`](#split) - Stream for the [`AsyncBufReadExt::split()`] method.
- [`Take`](#take) - Reader for the [`AsyncReadExt::take()`] method.
- [`WriteAllFuture`](#writeallfuture) - Future for the [`AsyncWriteExt::write_all()`] method.
- [`WriteFuture`](#writefuture) - Future for the [`AsyncWriteExt::write()`] method.
- [`WriteHalf`](#writehalf) - The write half returned by [`split()`].
- [`WriteVectoredFuture`](#writevectoredfuture) - Future for the [`AsyncWriteExt::write_vectored()`] method.

**Functions**

- [`copy`](#copy) - Copies the entire contents of a reader into a writer.
- [`empty`](#empty) - Creates an empty reader.
- [`repeat`](#repeat) - Creates an infinite reader that reads the same byte repeatedly.
- [`sink`](#sink) - Creates a writer that consumes and drops all data.
- [`split`](#split) - Splits a stream into [`AsyncRead`] and [`AsyncWrite`] halves.

**Traits**

- [`AsyncBufReadExt`](#asyncbufreadext) - Extension trait for [`AsyncBufRead`].
- [`AsyncReadExt`](#asyncreadext) - Extension trait for [`AsyncRead`].
- [`AsyncSeekExt`](#asyncseekext) - Extension trait for [`AsyncSeek`].
- [`AsyncWriteExt`](#asyncwriteext) - Extension trait for [`AsyncWrite`].

**Type Aliases**

- [`BoxedReader`](#boxedreader) - Type alias for `Pin<Box<dyn AsyncRead + Send + 'static>>`.
- [`BoxedWriter`](#boxedwriter) - Type alias for `Pin<Box<dyn AsyncWrite + Send + 'static>>`.

---

## futures_lite::io::AssertAsync

*Struct*

Asserts that a type implementing [`std::io`] traits can be used as an async type.

The underlying I/O handle should never block nor return the [`ErrorKind::WouldBlock`] error.
This is usually the case for in-memory buffered I/O.

# Examples

```
use futures_lite::io::{AssertAsync, AsyncReadExt};

let reader: &[u8] = b"hello";

# spin_on::spin_on(async {
let mut async_reader = AssertAsync::new(reader);
let mut contents = String::new();

// This line works in async manner - note that there is await:
async_reader.read_to_string(&mut contents).await?;
# std::io::Result::Ok(()) });
```

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn new(io: T) -> Self` - Wraps an I/O handle implementing [`std::io`] traits.
- `fn get_ref(self: &Self) -> &T` - Gets a reference to the inner I/O handle.
- `fn get_mut(self: & mut Self) -> & mut T` - Gets a mutable reference to the inner I/O handle.
- `fn into_inner(self: Self) -> T` - Extracts the inner I/O handle.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **AsyncWrite**
  - `fn poll_write(self: Pin<& mut Self>, _: & mut Context, buf: &[u8]) -> Poll<Result<usize>>`
  - `fn poll_write_vectored(self: Pin<& mut Self>, _: & mut Context, bufs: &[IoSlice]) -> Poll<Result<usize>>`
  - `fn poll_flush(self: Pin<& mut Self>, _: & mut Context) -> Poll<Result<()>>`
  - `fn poll_close(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Result<()>>`
- **AsyncSeek**
  - `fn poll_seek(self: Pin<& mut Self>, _: & mut Context, pos: SeekFrom) -> Poll<Result<u64>>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **AsyncRead**
  - `fn poll_read(self: Pin<& mut Self>, _: & mut Context, buf: & mut [u8]) -> Poll<Result<usize>>`
  - `fn poll_read_vectored(self: Pin<& mut Self>, _: & mut Context, bufs: & mut [IoSliceMut]) -> Poll<Result<usize>>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::io::AsyncAsSync

*Struct*

A wrapper around a type that implements `AsyncRead` or `AsyncWrite` that converts `Pending`
polls to `WouldBlock` errors.

This wrapper can be used as a compatibility layer between `AsyncRead` and `Read`, for types
that take `Read` as a parameter.

# Examples

```
use std::io::Read;
use std::task::{Poll, Context};

fn poll_for_io(cx: &mut Context<'_>) -> Poll<usize> {
    // Assume we have a library that's built around `Read` and `Write` traits.
    use cooltls::Session;

    // We want to use it with our writer that implements `AsyncWrite`.
    let writer = Stream::new();

    // First, we wrap our `Writer` with `AsyncAsSync` to convert `Pending` polls to `WouldBlock`.
    use futures_lite::io::AsyncAsSync;
    let writer = AsyncAsSync::new(cx, writer);

    // Now, we can use it with `cooltls`.
    let mut session = Session::new(writer);

    // Match on the result of `read()` and translate it to poll.
    match session.read(&mut [0; 1024]) {
        Ok(n) => Poll::Ready(n),
        Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => Poll::Pending,
        Err(err) => panic!("unexpected error: {}", err),
    }
}

// Usually, poll-based functions are best wrapped using `poll_fn`.
use futures_lite::future::poll_fn;
# futures_lite::future::block_on(async {
poll_fn(|cx| poll_for_io(cx)).await;
# });
# struct Stream;
# impl Stream {
#     fn new() -> Stream {
#         Stream
#     }
# }
# impl futures_lite::io::AsyncRead for Stream {
#     fn poll_read(self: std::pin::Pin<&mut Self>, _: &mut Context<'_>, _: &mut [u8]) -> Poll<std::io::Result<usize>> {
#         Poll::Ready(Ok(0))
#     }
# }
# mod cooltls {
#     pub struct Session<W> {
#         reader: W,
#     }
#     impl<W> Session<W> {
#         pub fn new(reader: W) -> Session<W> {
#             Session { reader }
#         }
#     }
#     impl<W: std::io::Read> std::io::Read for Session<W> {
#         fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
#             self.reader.read(buf)
#         }
#     }
# }
```

**Generic Parameters:**
- 'r
- 'ctx
- T

**Fields:**
- `context: &'r  mut std::task::Context<'ctx>` - The context we are using to poll the future.
- `inner: T` - The actual reader/writer we are wrapping.

**Methods:**

- `fn new(context: &'r  mut Context<'ctx>, inner: T) -> Self` - Wraps an I/O handle implementing [`AsyncRead`] or [`AsyncWrite`] traits.
- `fn close(self: & mut Self) -> Result<()>` - Attempt to shutdown the I/O handle.
- `fn poll_with<R, impl FnOnce(Pin<&mut T>, &mut Context<'_>) -> Poll<Result<R>>>(self: & mut Self, f: impl Trait) -> Result<R>` - Poll this `AsyncAsSync` for some function.

**Trait Implementations:**

- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut T`
- **Borrow**
  - `fn borrow(self: &Self) -> &T`
- **Seek**
  - `fn seek(self: & mut Self, pos: SeekFrom) -> Result<u64>`
- **Write**
  - `fn write(self: & mut Self, buf: &[u8]) -> Result<usize>`
  - `fn write_vectored(self: & mut Self, bufs: &[IoSlice]) -> Result<usize>`
  - `fn flush(self: & mut Self) -> Result<()>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **BorrowMut**
  - `fn borrow_mut(self: & mut Self) -> & mut T`
- **AsRef**
  - `fn as_ref(self: &Self) -> &T`
- **Read**
  - `fn read(self: & mut Self, buf: & mut [u8]) -> Result<usize>`
  - `fn read_vectored(self: & mut Self, bufs: & mut [IoSliceMut]) -> Result<usize>`



## futures_lite::io::AsyncBufReadExt

*Trait*

Extension trait for [`AsyncBufRead`].

**Methods:**

- `fill_buf`: Returns the contents of the internal buffer, filling it with more data if empty.
- `consume`: Consumes `amt` buffered bytes.
- `read_until`: Reads all bytes and appends them into `buf` until the delimiter `byte` or EOF is found.
- `read_line`: Reads all bytes and appends them into `buf` until a newline (the 0xA byte) or EOF is found.
- `lines`: Returns a stream over the lines of this byte stream.
- `split`: Returns a stream over the contents of this reader split on the specified `byte`.



## futures_lite::io::AsyncReadExt

*Trait*

Extension trait for [`AsyncRead`].

**Methods:**

- `read`: Reads some bytes from the byte stream.
- `read_vectored`: Like [`read()`][`AsyncReadExt::read()`], except it reads into a slice of buffers.
- `read_to_end`: Reads the entire contents and appends them to a [`Vec`].
- `read_to_string`: Reads the entire contents and appends them to a [`String`].
- `read_exact`: Reads the exact number of bytes required to fill `buf`.
- `take`: Creates an adapter which will read at most `limit` bytes from it.
- `bytes`: Converts this [`AsyncRead`] into a [`Stream`] of bytes.
- `chain`: Creates an adapter which will chain this stream with another.
- `boxed_reader`: Boxes the reader and changes its type to `dyn AsyncRead + Send + 'a`.



## futures_lite::io::AsyncSeekExt

*Trait*

Extension trait for [`AsyncSeek`].

**Methods:**

- `seek`: Seeks to a new position in a byte stream.



## futures_lite::io::AsyncWriteExt

*Trait*

Extension trait for [`AsyncWrite`].

**Methods:**

- `write`: Writes some bytes into the byte stream.
- `write_vectored`: Like [`write()`][`AsyncWriteExt::write()`], except that it writes a slice of buffers.
- `write_all`: Writes an entire buffer into the byte stream.
- `flush`: Flushes the stream to ensure that all buffered contents reach their destination.
- `close`: Closes the writer.
- `boxed_writer`: Boxes the writer and changes its type to `dyn AsyncWrite + Send + 'a`.



## futures_lite::io::BlockOn

*Struct*

Blocks on all async I/O operations and implements [`std::io`] traits.

Sometimes async I/O needs to be used in a blocking manner. If calling [`future::block_on()`]
manually all the time becomes too tedious, use this type for more convenient blocking on async
I/O operations.

This type implements traits [`Read`][`std::io::Read`], [`Write`][`std::io::Write`], or
[`Seek`][`std::io::Seek`] if the inner type implements [`AsyncRead`], [`AsyncWrite`], or
[`AsyncSeek`], respectively.

If writing data through the [`Write`][`std::io::Write`] trait, make sure to flush before
dropping the [`BlockOn`] handle or some buffered data might get lost.

# Examples

```
use futures_lite::io::BlockOn;
use futures_lite::pin;
use std::io::Read;

let reader: &[u8] = b"hello";
pin!(reader);

let mut blocking_reader = BlockOn::new(reader);
let mut contents = String::new();

// This line blocks - note that there is no await:
blocking_reader.read_to_string(&mut contents)?;
# std::io::Result::Ok(())
```

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn new(io: T) -> BlockOn<T>` - Wraps an async I/O handle into a blocking interface.
- `fn get_ref(self: &Self) -> &T` - Gets a reference to the async I/O handle.
- `fn get_mut(self: & mut Self) -> & mut T` - Gets a mutable reference to the async I/O handle.
- `fn into_inner(self: Self) -> T` - Extracts the inner async I/O handle.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Seek**
  - `fn seek(self: & mut Self, pos: SeekFrom) -> Result<u64>`
- **Write**
  - `fn write(self: & mut Self, buf: &[u8]) -> Result<usize>`
  - `fn flush(self: & mut Self) -> Result<()>`
- **Read**
  - `fn read(self: & mut Self, buf: & mut [u8]) -> Result<usize>`
- **BufRead**
  - `fn fill_buf(self: & mut Self) -> Result<&[u8]>`
  - `fn consume(self: & mut Self, amt: usize)`



## futures_lite::io::BoxedReader

*Type Alias*: `std::pin::Pin<std::boxed::Box<dyn AsyncRead>>`

Type alias for `Pin<Box<dyn AsyncRead + Send + 'static>>`.

# Examples

```
use futures_lite::io::AsyncReadExt;

let reader = [1, 2, 3].boxed_reader();
```



## futures_lite::io::BoxedWriter

*Type Alias*: `std::pin::Pin<std::boxed::Box<dyn AsyncWrite>>`

Type alias for `Pin<Box<dyn AsyncWrite + Send + 'static>>`.

# Examples

```
use futures_lite::io::AsyncWriteExt;

let writer = Vec::<u8>::new().boxed_writer();
```



## futures_lite::io::BufReader

*Struct*

Adds buffering to a reader.

It can be excessively inefficient to work directly with an [`AsyncRead`] instance. A
[`BufReader`] performs large, infrequent reads on the underlying [`AsyncRead`] and
maintains an in-memory buffer of the incoming byte stream.

[`BufReader`] can improve the speed of programs that make *small* and *repeated* reads to
the same file or networking socket. It does not help when reading very large amounts at
once, or reading just once or a few times. It also provides no advantage when reading from
a source that is already in memory, like a `Vec<u8>`.

When a [`BufReader`] is dropped, the contents of its buffer are discarded. Creating
multiple instances of [`BufReader`] on the same reader can cause data loss.

# Examples

```
use futures_lite::io::{AsyncBufReadExt, BufReader};

# spin_on::spin_on(async {
let input: &[u8] = b"hello";
let mut reader = BufReader::new(input);

let mut line = String::new();
reader.read_line(&mut line).await?;
# std::io::Result::Ok(()) });
```

**Generic Parameters:**
- R

**Methods:**

- `fn new(inner: R) -> BufReader<R>` - Creates a buffered reader with the default buffer capacity.
- `fn with_capacity(capacity: usize, inner: R) -> BufReader<R>` - Creates a buffered reader with the specified capacity.
- `fn get_ref(self: &Self) -> &R` - Gets a reference to the underlying reader.
- `fn get_mut(self: & mut Self) -> & mut R` - Gets a mutable reference to the underlying reader.
- `fn buffer(self: &Self) -> &[u8]` - Returns a reference to the internal buffer.
- `fn into_inner(self: Self) -> R` - Unwraps the buffered reader, returning the underlying reader.

**Trait Implementations:**

- **AsyncSeek**
  - `fn poll_seek(self: Pin<& mut Self>, cx: & mut Context, pos: SeekFrom) -> Poll<Result<u64>>` - Seeks to an offset, in bytes, in the underlying reader.
- **AsyncWrite**
  - `fn poll_write(self: Pin<& mut Self>, cx: & mut Context, buf: &[u8]) -> Poll<Result<usize>>`
  - `fn poll_flush(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Result<()>>`
  - `fn poll_close(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Result<()>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **AsyncRead**
  - `fn poll_read(self: Pin<& mut Self>, cx: & mut Context, buf: & mut [u8]) -> Poll<Result<usize>>`
  - `fn poll_read_vectored(self: Pin<& mut Self>, cx: & mut Context, bufs: & mut [IoSliceMut]) -> Poll<Result<usize>>`
- **AsyncBufRead**
  - `fn poll_fill_buf<'a>(self: Pin<&'a  mut Self>, cx: & mut Context) -> Poll<Result<&'a [u8]>>`
  - `fn consume(self: Pin<& mut Self>, amt: usize)`



## futures_lite::io::BufWriter

*Struct*

Adds buffering to a writer.

It can be excessively inefficient to work directly with something that implements
[`AsyncWrite`]. For example, every call to [`write()`][`AsyncWriteExt::write()`] on a TCP
stream results in a system call. A [`BufWriter`] keeps an in-memory buffer of data and
writes it to the underlying writer in large, infrequent batches.

[`BufWriter`] can improve the speed of programs that make *small* and *repeated* writes to
the same file or networking socket. It does not help when writing very large amounts at
once, or writing just once or a few times. It also provides no advantage when writing to a
destination that is in memory, like a `Vec<u8>`.

Unlike [`std::io::BufWriter`], this type does not write out the contents of its buffer when
it is dropped. Therefore, it is important that users explicitly flush the buffer before
dropping the [`BufWriter`].

# Examples

```
use futures_lite::io::{AsyncWriteExt, BufWriter};

# spin_on::spin_on(async {
let mut output = Vec::new();
let mut writer = BufWriter::new(&mut output);

writer.write_all(b"hello").await?;
writer.flush().await?;
# std::io::Result::Ok(()) });
```

**Generic Parameters:**
- W

**Methods:**

- `fn new(inner: W) -> BufWriter<W>` - Creates a buffered writer with the default buffer capacity.
- `fn with_capacity(capacity: usize, inner: W) -> BufWriter<W>` - Creates a buffered writer with the specified buffer capacity.
- `fn get_ref(self: &Self) -> &W` - Gets a reference to the underlying writer.
- `fn get_mut(self: & mut Self) -> & mut W` - Gets a mutable reference to the underlying writer.
- `fn into_inner(self: Self) -> W` - Unwraps the buffered writer, returning the underlying writer.
- `fn buffer(self: &Self) -> &[u8]` - Returns a reference to the internal buffer.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **AsyncSeek**
  - `fn poll_seek(self: Pin<& mut Self>, cx: & mut Context, pos: SeekFrom) -> Poll<Result<u64>>` - Seek to the offset, in bytes, in the underlying writer.
- **AsyncWrite**
  - `fn poll_write(self: Pin<& mut Self>, cx: & mut Context, buf: &[u8]) -> Poll<Result<usize>>`
  - `fn poll_flush(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Result<()>>`
  - `fn poll_close(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Result<()>>`



## futures_lite::io::Bytes

*Struct*

Reader for the [`AsyncReadExt::bytes()`] method.

**Generic Parameters:**
- R

**Trait Implementations:**

- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
- **AsyncRead**
  - `fn poll_read(self: Pin<& mut Self>, cx: & mut Context, buf: & mut [u8]) -> Poll<Result<usize>>`
  - `fn poll_read_vectored(self: Pin<& mut Self>, cx: & mut Context, bufs: & mut [IoSliceMut]) -> Poll<Result<usize>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::io::Chain

*Struct*

Reader for the [`AsyncReadExt::chain()`] method.

**Generic Parameters:**
- R1
- R2

**Methods:**

- `fn get_ref(self: &Self) -> (&R1, &R2)` - Gets references to the underlying readers.
- `fn get_mut(self: & mut Self) -> (& mut R1, & mut R2)` - Gets mutable references to the underlying readers.
- `fn into_inner(self: Self) -> (R1, R2)` - Unwraps the adapter, returning the underlying readers.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **AsyncRead**
  - `fn poll_read(self: Pin<& mut Self>, cx: & mut Context, buf: & mut [u8]) -> Poll<Result<usize>>`
  - `fn poll_read_vectored(self: Pin<& mut Self>, cx: & mut Context, bufs: & mut [IoSliceMut]) -> Poll<Result<usize>>`
- **AsyncBufRead**
  - `fn poll_fill_buf(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Result<&[u8]>>`
  - `fn consume(self: Pin<& mut Self>, amt: usize)`



## futures_lite::io::CloseFuture

*Struct*

Future for the [`AsyncWriteExt::close()`] method.

**Generic Parameters:**
- 'a
- W

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`



## futures_lite::io::Cursor

*Struct*

Gives an in-memory buffer a cursor for reading and writing.

# Examples

```
use futures_lite::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt, Cursor, SeekFrom};

# spin_on::spin_on(async {
let mut bytes = b"hello".to_vec();
let mut cursor = Cursor::new(&mut bytes);

// Overwrite 'h' with 'H'.
cursor.write_all(b"H").await?;

// Move the cursor one byte forward.
cursor.seek(SeekFrom::Current(1)).await?;

// Read a byte.
let mut byte = [0];
cursor.read_exact(&mut byte).await?;
assert_eq!(&byte, b"l");

// Check the final buffer.
assert_eq!(bytes, b"Hello");
# std::io::Result::Ok(()) });
```

**Generic Parameters:**
- T

**Methods:**

- `fn new(inner: T) -> Cursor<T>` - Creates a cursor for an in-memory buffer.
- `fn get_ref(self: &Self) -> &T` - Gets a reference to the underlying buffer.
- `fn get_mut(self: & mut Self) -> & mut T` - Gets a mutable reference to the underlying buffer.
- `fn into_inner(self: Self) -> T` - Unwraps the cursor, returning the underlying buffer.
- `fn position(self: &Self) -> u64` - Returns the current position of this cursor.
- `fn set_position(self: & mut Self, pos: u64)` - Sets the position of this cursor.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **AsyncSeek**
  - `fn poll_seek(self: Pin<& mut Self>, _: & mut Context, pos: SeekFrom) -> Poll<Result<u64>>`
- **AsyncWrite**
  - `fn poll_write(self: Pin<& mut Self>, _: & mut Context, buf: &[u8]) -> Poll<Result<usize>>`
  - `fn poll_write_vectored(self: Pin<& mut Self>, _: & mut Context, bufs: &[IoSlice]) -> Poll<Result<usize>>`
  - `fn poll_flush(self: Pin<& mut Self>, _: & mut Context) -> Poll<Result<()>>`
  - `fn poll_close(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Result<()>>`
- **AsyncRead**
  - `fn poll_read(self: Pin<& mut Self>, _cx: & mut Context, buf: & mut [u8]) -> Poll<Result<usize>>`
  - `fn poll_read_vectored(self: Pin<& mut Self>, _: & mut Context, bufs: & mut [IoSliceMut]) -> Poll<Result<usize>>`
- **AsyncBufRead**
  - `fn poll_fill_buf(self: Pin<& mut Self>, _: & mut Context) -> Poll<Result<&[u8]>>`
  - `fn consume(self: Pin<& mut Self>, amt: usize)`
- **Default**
  - `fn default() -> Self`
- **AsyncWrite**
  - `fn poll_write(self: Pin<& mut Self>, _: & mut Context, buf: &[u8]) -> Poll<Result<usize>>`
  - `fn poll_close(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Result<()>>`
  - `fn poll_flush(self: Pin<& mut Self>, _: & mut Context) -> Poll<Result<()>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **AsyncWrite**
  - `fn poll_write(self: Pin<& mut Self>, _: & mut Context, buf: &[u8]) -> Poll<Result<usize>>`
  - `fn poll_close(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Result<()>>`
  - `fn poll_flush(self: Pin<& mut Self>, _: & mut Context) -> Poll<Result<()>>`



## futures_lite::io::Empty

*Struct*

Reader for the [`empty()`] function.

**Trait Implementations:**

- **AsyncBufRead**
  - `fn poll_fill_buf<'a>(self: Pin<&'a  mut Self>, _: & mut Context) -> Poll<Result<&'a [u8]>>`
  - `fn consume(self: Pin<& mut Self>, _: usize)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **AsyncRead**
  - `fn poll_read(self: Pin<& mut Self>, _: & mut Context, _: & mut [u8]) -> Poll<Result<usize>>`



## futures_lite::io::FillBuf

*Struct*

Future for the [`AsyncBufReadExt::fill_buf()`] method.

**Generic Parameters:**
- 'a
- R

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`



## futures_lite::io::FlushFuture

*Struct*

Future for the [`AsyncWriteExt::flush()`] method.

**Generic Parameters:**
- 'a
- W

**Trait Implementations:**

- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::io::Lines

*Struct*

Stream for the [`AsyncBufReadExt::lines()`] method.

**Generic Parameters:**
- R

**Trait Implementations:**

- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::io::ReadExactFuture

*Struct*

Future for the [`AsyncReadExt::read_exact()`] method.

**Generic Parameters:**
- 'a
- R

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`



## futures_lite::io::ReadFuture

*Struct*

Future for the [`AsyncReadExt::read()`] method.

**Generic Parameters:**
- 'a
- R

**Trait Implementations:**

- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::io::ReadHalf

*Struct*

The read half returned by [`split()`].

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **AsyncRead**
  - `fn poll_read(self: Pin<& mut Self>, cx: & mut Context, buf: & mut [u8]) -> Poll<Result<usize>>`
  - `fn poll_read_vectored(self: Pin<& mut Self>, cx: & mut Context, bufs: & mut [IoSliceMut]) -> Poll<Result<usize>>`



## futures_lite::io::ReadLineFuture

*Struct*

Future for the [`AsyncBufReadExt::read_line()`] method.

**Generic Parameters:**
- 'a
- R

**Trait Implementations:**

- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::io::ReadToEndFuture

*Struct*

Future for the [`AsyncReadExt::read_to_end()`] method.

**Generic Parameters:**
- 'a
- R

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`



## futures_lite::io::ReadToStringFuture

*Struct*

Future for the [`AsyncReadExt::read_to_string()`] method.

**Generic Parameters:**
- 'a
- R

**Trait Implementations:**

- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::io::ReadUntilFuture

*Struct*

Future for the [`AsyncBufReadExt::read_until()`] method.

**Generic Parameters:**
- 'a
- R

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`



## futures_lite::io::ReadVectoredFuture

*Struct*

Future for the [`AsyncReadExt::read_vectored()`] method.

**Generic Parameters:**
- 'a
- R

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`



## futures_lite::io::Repeat

*Struct*

Reader for the [`repeat()`] function.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **AsyncRead**
  - `fn poll_read(self: Pin<& mut Self>, _: & mut Context, buf: & mut [u8]) -> Poll<Result<usize>>`



## futures_lite::io::SeekFuture

*Struct*

Future for the [`AsyncSeekExt::seek()`] method.

**Generic Parameters:**
- 'a
- S

**Trait Implementations:**

- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::io::Sink

*Struct*

Writer for the [`sink()`] function.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **AsyncWrite**
  - `fn poll_write(self: Pin<& mut Self>, _: & mut Context, buf: &[u8]) -> Poll<Result<usize>>`
  - `fn poll_flush(self: Pin<& mut Self>, _: & mut Context) -> Poll<Result<()>>`
  - `fn poll_close(self: Pin<& mut Self>, _: & mut Context) -> Poll<Result<()>>`



## futures_lite::io::Split

*Struct*

Stream for the [`AsyncBufReadExt::split()`] method.

**Generic Parameters:**
- R

**Trait Implementations:**

- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::io::Take

*Struct*

Reader for the [`AsyncReadExt::take()`] method.

**Generic Parameters:**
- R

**Methods:**

- `fn limit(self: &Self) -> u64` - Returns the number of bytes before this adapter will return EOF.
- `fn set_limit(self: & mut Self, limit: u64)` - Puts a limit on the number of bytes.
- `fn get_ref(self: &Self) -> &R` - Gets a reference to the underlying reader.
- `fn get_mut(self: & mut Self) -> & mut R` - Gets a mutable reference to the underlying reader.
- `fn into_inner(self: Self) -> R` - Unwraps the adapter, returning the underlying reader.

**Trait Implementations:**

- **AsyncRead**
  - `fn poll_read(self: Pin<& mut Self>, cx: & mut Context, buf: & mut [u8]) -> Poll<Result<usize>>`
- **AsyncBufRead**
  - `fn poll_fill_buf(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Result<&[u8]>>`
  - `fn consume(self: Pin<& mut Self>, amt: usize)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::io::WriteAllFuture

*Struct*

Future for the [`AsyncWriteExt::write_all()`] method.

**Generic Parameters:**
- 'a
- W

**Trait Implementations:**

- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::io::WriteFuture

*Struct*

Future for the [`AsyncWriteExt::write()`] method.

**Generic Parameters:**
- 'a
- W

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`



## futures_lite::io::WriteHalf

*Struct*

The write half returned by [`split()`].

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **AsyncWrite**
  - `fn poll_write(self: Pin<& mut Self>, cx: & mut Context, buf: &[u8]) -> Poll<Result<usize>>`
  - `fn poll_flush(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Result<()>>`
  - `fn poll_close(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Result<()>>`



## futures_lite::io::WriteVectoredFuture

*Struct*

Future for the [`AsyncWriteExt::write_vectored()`] method.

**Generic Parameters:**
- 'a
- W

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`



## futures_lite::io::copy

*Function*

Copies the entire contents of a reader into a writer.

This function will read data from `reader` and write it into `writer` in a streaming fashion
until `reader` returns EOF.

On success, returns the total number of bytes copied.

# Examples

```
use futures_lite::io::{self, BufReader, BufWriter};

# spin_on::spin_on(async {
let input: &[u8] = b"hello";
let reader = BufReader::new(input);

let mut output = Vec::new();
let writer = BufWriter::new(&mut output);

io::copy(reader, writer).await?;
# std::io::Result::Ok(()) });
```

```rust
fn copy<R, W>(reader: R, writer: W) -> Result<u64>
```



## futures_lite::io::empty

*Function*

Creates an empty reader.

# Examples

```
use futures_lite::io::{self, AsyncReadExt};

# spin_on::spin_on(async {
let mut reader = io::empty();

let mut contents = Vec::new();
reader.read_to_end(&mut contents).await?;
assert!(contents.is_empty());
# std::io::Result::Ok(()) });
```

```rust
fn empty() -> Empty
```



## futures_lite::io::repeat

*Function*

Creates an infinite reader that reads the same byte repeatedly.

# Examples

```
use futures_lite::io::{self, AsyncReadExt};

# spin_on::spin_on(async {
let mut reader = io::repeat(b'a');

let mut contents = vec![0; 5];
reader.read_exact(&mut contents).await?;
assert_eq!(contents, b"aaaaa");
# std::io::Result::Ok(()) });
```

```rust
fn repeat(byte: u8) -> Repeat
```



## futures_lite::io::sink

*Function*

Creates a writer that consumes and drops all data.

# Examples

```
use futures_lite::io::{self, AsyncWriteExt};

# spin_on::spin_on(async {
let mut writer = io::sink();
writer.write_all(b"hello").await?;
# std::io::Result::Ok(()) });
```

```rust
fn sink() -> Sink
```



## futures_lite::io::split

*Function*

Splits a stream into [`AsyncRead`] and [`AsyncWrite`] halves.

# Examples

```
use futures_lite::io::{self, Cursor};

# spin_on::spin_on(async {
let stream = Cursor::new(vec![]);
let (mut reader, mut writer) = io::split(stream);
# std::io::Result::Ok(()) });
```

```rust
fn split<T>(stream: T) -> (ReadHalf<T>, WriteHalf<T>)
```



