**piper > Reader**

# Module: Reader

## Contents

**Functions**

- [`consume`](#consume) - Consume `amt` bytes from the pipe.
- [`peek_buf`](#peek_buf) - Return the contents of the internal buffer that are available immediately.
- [`poll`](#poll) - Poll for data to become available in the pipe or the write side to be closed.

---

## piper::Reader::consume

*Function*

Consume `amt` bytes from the pipe.

Panics if `amt` is greater than the length of the buffer returned by [`Self::peek_buf()`].

```rust
fn consume(self: & mut Self, amt: usize)
```



## piper::Reader::peek_buf

*Function*

Return the contents of the internal buffer that are available immediately.

Call [`Self::consume()`] to consume the bytes returned by this method. The buffer might
not re-fill until another call to [`Self::poll()`] returns `Poll::Ready`.

```rust
fn peek_buf(self: &Self) -> &[u8]
```



## piper::Reader::poll

*Function*

Poll for data to become available in the pipe or the write side to be closed.

Returns `Poll::Ready(true)` when data is ready. Call
[`peek_buf()`][Self::peek_buf] to access the data, and
[`consume()`][Self::consume] to advance the read position.

A return value of `Poll::Ready(false)` indicates that the pipe is closed.

If no data is available, this method will return `Poll::Pending` and register the waker
to receive a notification when data is written to the pipe or the write end is closed.

Unlike `AsyncBufRead::poll_fill_buf` method, this method is infallible and does not
require the `std` feature. It separates the polling, buffer access, and consume steps
for compatibility with `poll_fn`'s lifetime requirements.

# Example

```
use futures_lite::{future, prelude::*};

# future::block_on(async {
let (mut r, mut w) = piper::pipe(1024);

// Write some data to the pipe.
w.write_all(b"hello world").await.unwrap();

future::poll_fn(|cx| r.poll(cx)).await;
let buf = r.peek_buf();
assert_eq!(buf, &b"hello world"[..buf.len()]);

// Consume one byte
r.consume(1);

future::poll_fn(|cx| r.poll(cx)).await;
let buf = r.peek_buf();
assert_eq!(buf, &b"ello world"[..buf.len()]);

r.consume(buf.len());
# });
```

```rust
fn poll(self: & mut Self, cx: & mut Context) -> Poll<bool>
```



