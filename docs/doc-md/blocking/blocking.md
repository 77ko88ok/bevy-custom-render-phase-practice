**blocking**

# Module: blocking

## Contents

**Structs**

- [`Unblock`](#unblock) - Runs blocking I/O on a thread pool.

**Functions**

- [`set_max_blocking_threads`](#set_max_blocking_threads) - Set the maximum number of threads used by the backing thread pool.
- [`unblock`](#unblock) - Runs blocking code on a thread pool.

---

## blocking::Unblock

*Struct*

Runs blocking I/O on a thread pool.

Blocking I/O must be isolated from async code. This type moves blocking I/O operations onto a
special thread pool while exposing a familiar async interface.

This type implements traits [`Stream`], [`AsyncRead`], [`AsyncWrite`], or [`AsyncSeek`] if the
inner type implements [`Iterator`], [`Read`], [`Write`], or [`Seek`], respectively.

# Caveats

[`Unblock`] is a low-level primitive, and as such it comes with some caveats.

For higher-level primitives built on top of [`Unblock`], look into [`async-fs`] or
[`async-process`] (on Windows).

[`async-fs`]: https://github.com/smol-rs/async-fs
[`async-process`]: https://github.com/smol-rs/async-process

[`Unblock`] communicates with I/O operations on the thread pool through a pipe. That means an
async read/write operation simply receives/sends some bytes from/into the pipe. When in reading
mode, the thread pool reads bytes from the I/O handle and forwards them into the pipe until it
becomes full. When in writing mode, the thread pool reads bytes from the pipe and forwards them
into the I/O handle.

Use [`Unblock::with_capacity()`] to configure the capacity of the pipe.

### Reading

If you create an [`Unblock`]`<`[`Stdin`][`std::io::Stdin`]`>`, read some bytes from it,
and then drop it, a blocked read operation may keep hanging on the thread pool. The next
attempt to read from stdin will lose bytes read by the hanging operation. This is a difficult
problem to solve, so make sure you only use a single stdin handle for the duration of the
entire program.

### Writing

If writing data through the [`AsyncWrite`] trait, make sure to flush before dropping the
[`Unblock`] handle or some buffered data might get lost.

### Seeking

Because of buffering in the pipe, if [`Unblock`] wraps a [`File`][`std::fs::File`], a single
read operation may move the file cursor farther than is the span of the operation. In fact,
reading just keeps going in the background until the pipe gets full. Keep this mind when
using [`AsyncSeek`] with [relative][`SeekFrom::Current`] offsets.

# Examples

```
use blocking::Unblock;
use futures_lite::prelude::*;

# futures_lite::future::block_on(async {
let mut stdout = Unblock::new(std::io::stdout());
stdout.write_all(b"Hello world!").await?;
stdout.flush().await?;
# std::io::Result::Ok(()) });
```

**Generic Parameters:**
- T

**Methods:**

- `fn new(io: T) -> Unblock<T>` - Wraps a blocking I/O handle into the async [`Unblock`] interface.
- `fn with_capacity(cap: usize, io: T) -> Unblock<T>` - Wraps a blocking I/O handle into the async [`Unblock`] interface with a custom buffer
- `fn get_mut(self: & mut Self) -> & mut T` - Gets a mutable reference to the blocking I/O handle.
- `fn with_mut<R, F>(self: & mut Self, op: F) -> R` - Performs a blocking operation on the I/O handle.
- `fn into_inner(self: Self) -> T` - Extracts the inner blocking I/O handle.

**Trait Implementations:**

- **AsyncSeek**
  - `fn poll_seek(self: Pin<& mut Self>, cx: & mut Context, pos: SeekFrom) -> Poll<io::Result<u64>>`
- **AsyncRead**
  - `fn poll_read(self: Pin<& mut Self>, cx: & mut Context, buf: & mut [u8]) -> Poll<io::Result<usize>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **AsyncWrite**
  - `fn poll_write(self: Pin<& mut Self>, cx: & mut Context, buf: &[u8]) -> Poll<io::Result<usize>>`
  - `fn poll_flush(self: Pin<& mut Self>, cx: & mut Context) -> Poll<io::Result<()>>`
  - `fn poll_close(self: Pin<& mut Self>, cx: & mut Context) -> Poll<io::Result<()>>`
- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<T as >::Item>>`



## blocking::set_max_blocking_threads

*Function*

Set the maximum number of threads used by the backing thread pool.

# Example

```no_run
use blocking::unblock;
use std::fs::{read_dir, File};
use std::io::prelude::*;
# use std::num::NonZeroUsize;

blocking::set_max_blocking_threads(NonZeroUsize::new(100).unwrap());

# fn test() -> std::io::Result<()> {
let mut files = Vec::new();
for entry in read_dir("/path/to/large/directory").unwrap() {
    files.push(unblock(move || -> std::io::Result<String> {
        let mut contents = String::new();
        let mut file = File::open(entry?.path())?;
        file.read_to_string(&mut contents)?;
        Ok(contents)
    }));
}
# Ok(())
# }
```

```rust
fn set_max_blocking_threads(threads: std::num::NonZeroUsize)
```



## blocking::unblock

*Function*

Runs blocking code on a thread pool.

# Examples

Read the contents of a file:

```no_run
use blocking::unblock;
use std::fs;

# futures_lite::future::block_on(async {
let contents = unblock(|| fs::read_to_string("file.txt")).await?;
# std::io::Result::Ok(()) });
```

Spawn a process:

```no_run
use blocking::unblock;
use std::process::Command;

# futures_lite::future::block_on(async {
let out = unblock(|| Command::new("dir").output()).await?;
# std::io::Result::Ok(()) });
```

```rust
fn unblock<T, F>(f: F) -> Task<T>
```



