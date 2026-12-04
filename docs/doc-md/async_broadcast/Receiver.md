**async_broadcast > Receiver**

# Module: Receiver

## Contents

**Functions**

- [`capacity`](#capacity) - Returns the channel capacity.
- [`close`](#close) - Closes the channel.
- [`deactivate`](#deactivate) - Downgrade to a [`InactiveReceiver`].
- [`inactive_receiver_count`](#inactive_receiver_count) - Returns the number of inactive receivers for the channel.
- [`is_closed`](#is_closed) - Returns `true` if the channel is closed.
- [`is_empty`](#is_empty) - Returns `true` if the channel is empty.
- [`is_full`](#is_full) - Returns `true` if the channel is full.
- [`len`](#len) - Returns the number of messages in the channel.
- [`overflow`](#overflow) - If overflow mode is enabled on this channel.
- [`poll_recv`](#poll_recv) - A low level poll method that is similar to [`Receiver::recv()`] or
- [`recv`](#recv) - Receives a message from the channel.
- [`recv_direct`](#recv_direct) - Receives a message from the channel without pinning the future to the heap.
- [`sender_count`](#sender_count) - Returns the number of senders for the channel.
- [`set_capacity`](#set_capacity) - Set the channel capacity.
- [`set_overflow`](#set_overflow) - Set overflow mode on the channel.
- [`try_recv`](#try_recv) - Attempts to receive a message from the channel.

---

## async_broadcast::Receiver::capacity

*Function*

Returns the channel capacity.

# Examples

```
use async_broadcast::broadcast;

let (_s, r) = broadcast::<i32>(5);
assert_eq!(r.capacity(), 5);
```

```rust
fn capacity(self: &Self) -> usize
```



## async_broadcast::Receiver::close

*Function*

Closes the channel.

Returns `true` if this call has closed the channel and it was not closed already.

The remaining messages can still be received.

# Examples

```
# futures_lite::future::block_on(async {
use async_broadcast::{broadcast, RecvError};

let (s, mut r) = broadcast(1);
s.broadcast(1).await.unwrap();
assert!(s.close());

assert_eq!(r.recv().await.unwrap(), 1);
assert_eq!(r.recv().await, Err(RecvError::Closed));
# });
```

```rust
fn close(self: &Self) -> bool
```



## async_broadcast::Receiver::deactivate

*Function*

Downgrade to a [`InactiveReceiver`].

An inactive receiver is one that can not and does not receive any messages. Its only purpose
is keep the associated channel open even when there are no (active) receivers. An inactive
receiver can be upgraded into a [`Receiver`] using [`InactiveReceiver::activate`] or
[`InactiveReceiver::activate_cloned`].

[`Sender::try_broadcast`] will return [`TrySendError::Inactive`] if only inactive
receivers exists for the associated channel and [`Sender::broadcast`] will wait until an
active receiver is available.

# Examples

```
# futures_lite::future::block_on(async {
use async_broadcast::{broadcast, TrySendError};

let (s, r) = broadcast(1);
let inactive = r.deactivate();
assert_eq!(s.try_broadcast(10), Err(TrySendError::Inactive(10)));

let mut r = inactive.activate();
assert_eq!(s.broadcast(10).await, Ok(None));
assert_eq!(r.recv().await, Ok(10));
# });
```

```rust
fn deactivate(self: Self) -> InactiveReceiver<T>
```



## async_broadcast::Receiver::inactive_receiver_count

*Function*

Returns the number of inactive receivers for the channel.

# Examples

```
use async_broadcast::broadcast;

let (s, r) = broadcast::<()>(1);
assert_eq!(s.receiver_count(), 1);
let r = r.deactivate();
assert_eq!(s.receiver_count(), 0);

let r2 = r.activate_cloned();
assert_eq!(r.receiver_count(), 1);
assert_eq!(r.inactive_receiver_count(), 1);
```

```rust
fn inactive_receiver_count(self: &Self) -> usize
```



## async_broadcast::Receiver::is_closed

*Function*

Returns `true` if the channel is closed.

# Examples

```
# futures_lite::future::block_on(async {
use async_broadcast::{broadcast, RecvError};

let (s, r) = broadcast::<()>(1);
assert!(!s.is_closed());

drop(r);
assert!(s.is_closed());
# });
```

```rust
fn is_closed(self: &Self) -> bool
```



## async_broadcast::Receiver::is_empty

*Function*

Returns `true` if the channel is empty.

# Examples

```
# futures_lite::future::block_on(async {
use async_broadcast::broadcast;

let (s, r) = broadcast(1);

assert!(s.is_empty());
s.broadcast(1).await;
assert!(!s.is_empty());
# });
```

```rust
fn is_empty(self: &Self) -> bool
```



## async_broadcast::Receiver::is_full

*Function*

Returns `true` if the channel is full.

# Examples

```
# futures_lite::future::block_on(async {
use async_broadcast::broadcast;

let (s, r) = broadcast(1);

assert!(!s.is_full());
s.broadcast(1).await;
assert!(s.is_full());
# });
```

```rust
fn is_full(self: &Self) -> bool
```



## async_broadcast::Receiver::len

*Function*

Returns the number of messages in the channel.

# Examples

```
# futures_lite::future::block_on(async {
use async_broadcast::broadcast;

let (s, r) = broadcast(2);
assert_eq!(s.len(), 0);

s.broadcast(1).await;
s.broadcast(2).await;
assert_eq!(s.len(), 2);
# });
```

```rust
fn len(self: &Self) -> usize
```



## async_broadcast::Receiver::overflow

*Function*

If overflow mode is enabled on this channel.

# Examples

```
use async_broadcast::broadcast;

let (_s, r) = broadcast::<i32>(5);
assert!(!r.overflow());
```

```rust
fn overflow(self: &Self) -> bool
```



## async_broadcast::Receiver::poll_recv

*Function*

A low level poll method that is similar to [`Receiver::recv()`] or
[`Receiver::recv_direct()`], and can be useful for building stream implementations which
use a [`Receiver`] under the hood and want to know if the stream has overflowed.

Prefer to use [`Receiver::recv()`] or [`Receiver::recv_direct()`] when otherwise possible.

# Errors

If the number of messages that have been sent has overflowed the channel capacity, a
[`RecvError::Overflowed`] variant is returned containing the number of items that
overflowed and were lost.

# Examples

This example shows how the [`Receiver::poll_recv`] method can be used to allow a custom
stream implementation to internally make use of a [`Receiver`]. This example implementation
differs from the stream implementation of [`Receiver`] because it returns an error if
the channel capacity overflows, which the built in [`Receiver`] stream doesn't do.

```
use futures_core::Stream;
use async_broadcast::{Receiver, RecvError};
use std::{pin::Pin, task::{Poll, Context}};

struct MyStream(Receiver<i32>);

impl futures_core::Stream for MyStream {
    type Item = Result<i32, RecvError>;
    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        Pin::new(&mut self.0).poll_recv(cx)
    }
}
```

```rust
fn poll_recv(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<Result<T, RecvError>>>
```



## async_broadcast::Receiver::recv

*Function*

Receives a message from the channel.

If the channel is empty, this method waits until there is a message.

If the channel is closed, this method receives a message or returns an error if there are
no more messages.

If this receiver has missed a message (only possible if overflow mode is enabled), then
this method returns an error and readjusts its cursor to point to the first available
message.

The future returned by this function is pinned to the heap. If the future being `Unpin` is
not important to you, or if you just `.await` this future, use the [`recv_direct`] method
instead.

# Examples

```
# futures_lite::future::block_on(async {
use async_broadcast::{broadcast, RecvError};

let (s, mut r1) = broadcast(1);
let mut r2 = r1.clone();

assert_eq!(s.broadcast(1).await, Ok(None));
drop(s);

assert_eq!(r1.recv().await, Ok(1));
assert_eq!(r1.recv().await, Err(RecvError::Closed));
assert_eq!(r2.recv().await, Ok(1));
assert_eq!(r2.recv().await, Err(RecvError::Closed));
# });
```

```rust
fn recv(self: & mut Self) -> Pin<Box<Recv<T>>>
```



## async_broadcast::Receiver::recv_direct

*Function*

Receives a message from the channel without pinning the future to the heap.

The future returned by this method is not `Unpin` and must be pinned before use. This is
the desired behavior if you just `.await` on the future. For other uses cases, use the
[`recv`] method instead.

# Examples

```
# futures_lite::future::block_on(async {
use async_broadcast::{broadcast, RecvError};

let (s, mut r1) = broadcast(1);
let mut r2 = r1.clone();

assert_eq!(s.broadcast(1).await, Ok(None));
drop(s);

assert_eq!(r1.recv_direct().await, Ok(1));
assert_eq!(r1.recv_direct().await, Err(RecvError::Closed));
assert_eq!(r2.recv_direct().await, Ok(1));
assert_eq!(r2.recv_direct().await, Err(RecvError::Closed));
# });
```

```rust
fn recv_direct(self: & mut Self) -> Recv<T>
```



## async_broadcast::Receiver::sender_count

*Function*

Returns the number of senders for the channel.

# Examples

```
# futures_lite::future::block_on(async {
use async_broadcast::broadcast;

let (s, r) = broadcast::<()>(1);
assert_eq!(s.sender_count(), 1);

let s2 = s.clone();
assert_eq!(s.sender_count(), 2);
# });
```

```rust
fn sender_count(self: &Self) -> usize
```



## async_broadcast::Receiver::set_capacity

*Function*

Set the channel capacity.

There are times when you need to change the channel's capacity after creating it. If the
`new_cap` is less than the number of messages in the channel, the oldest messages will be
dropped to shrink the channel.

# Examples

```
use async_broadcast::{broadcast, TrySendError, TryRecvError};

let (s, mut r) = broadcast::<i32>(3);
assert_eq!(r.capacity(), 3);
s.try_broadcast(1).unwrap();
s.try_broadcast(2).unwrap();
s.try_broadcast(3).unwrap();

r.set_capacity(1);
assert_eq!(r.capacity(), 1);
assert_eq!(r.try_recv(), Err(TryRecvError::Overflowed(2)));
assert_eq!(r.try_recv().unwrap(), 3);
assert_eq!(r.try_recv(), Err(TryRecvError::Empty));
s.try_broadcast(1).unwrap();
assert_eq!(s.try_broadcast(2), Err(TrySendError::Full(2)));

r.set_capacity(2);
assert_eq!(r.capacity(), 2);
s.try_broadcast(2).unwrap();
assert_eq!(s.try_broadcast(2), Err(TrySendError::Full(2)));
```

```rust
fn set_capacity(self: & mut Self, new_cap: usize)
```



## async_broadcast::Receiver::set_overflow

*Function*

Set overflow mode on the channel.

When overflow mode is set, broadcasting to the channel will succeed even if the channel is
full. It achieves that by removing the oldest message from the channel.

# Examples

```
use async_broadcast::{broadcast, TrySendError, TryRecvError};

let (s, mut r) = broadcast::<i32>(2);
s.try_broadcast(1).unwrap();
s.try_broadcast(2).unwrap();
assert_eq!(s.try_broadcast(3), Err(TrySendError::Full(3)));
r.set_overflow(true);
assert_eq!(s.try_broadcast(3).unwrap(), Some(1));
assert_eq!(s.try_broadcast(4).unwrap(), Some(2));

assert_eq!(r.try_recv(), Err(TryRecvError::Overflowed(2)));
assert_eq!(r.try_recv().unwrap(), 3);
assert_eq!(r.try_recv().unwrap(), 4);
assert_eq!(r.try_recv(), Err(TryRecvError::Empty));
```

```rust
fn set_overflow(self: & mut Self, overflow: bool)
```



## async_broadcast::Receiver::try_recv

*Function*

Attempts to receive a message from the channel.

If the channel is empty or closed, this method returns an error.

If this receiver has missed a message (only possible if overflow mode is enabled), then
this method returns an error and readjusts its cursor to point to the first available
message.

# Examples

```
# futures_lite::future::block_on(async {
use async_broadcast::{broadcast, TryRecvError};

let (s, mut r1) = broadcast(1);
let mut r2 = r1.clone();
assert_eq!(s.broadcast(1).await, Ok(None));

assert_eq!(r1.try_recv(), Ok(1));
assert_eq!(r1.try_recv(), Err(TryRecvError::Empty));
assert_eq!(r2.try_recv(), Ok(1));
assert_eq!(r2.try_recv(), Err(TryRecvError::Empty));

drop(s);
assert_eq!(r1.try_recv(), Err(TryRecvError::Closed));
assert_eq!(r2.try_recv(), Err(TryRecvError::Closed));
# });
```

```rust
fn try_recv(self: & mut Self) -> Result<T, TryRecvError>
```



