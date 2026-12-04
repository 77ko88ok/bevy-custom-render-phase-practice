**async_broadcast > Sender**

# Module: Sender

## Contents

**Functions**

- [`broadcast`](#broadcast) - Broadcasts a message on the channel.
- [`close`](#close) - Closes the channel.
- [`inactive_receiver_count`](#inactive_receiver_count) - Returns the number of inactive receivers for the channel.
- [`set_await_active`](#set_await_active) - Specify if sender will wait for active receivers.
- [`set_overflow`](#set_overflow) - Set overflow mode on the channel.
- [`try_broadcast`](#try_broadcast) - Attempts to broadcast a message on the channel.

---

## async_broadcast::Sender::broadcast

*Function*

Broadcasts a message on the channel.

If the channel is full, this method waits until there is space for a message unless:

1. overflow mode (set through [`Sender::set_overflow`]) is enabled, in which case it removes
   the oldest message from the channel to make room for the new message. The removed message
   is returned to the caller.
2. this behavior is disabled using [`Sender::set_await_active`], in which case, it returns
   [`SendError`] immediately.

If the channel is closed, this method returns an error.

The future returned by this function is pinned to the heap. If the future being `Unpin` is
not important to you, or if you just `.await` this future, use the [`broadcast_direct`] method
instead.

# Examples

```
# futures_lite::future::block_on(async {
use async_broadcast::{broadcast, SendError};

let (s, r) = broadcast(1);

assert_eq!(s.broadcast(1).await, Ok(None));
drop(r);
assert_eq!(s.broadcast(2).await, Err(SendError(2)));
# });
```

```rust
fn broadcast(self: &Self, msg: T) -> Pin<Box<Send<T>>>
```



## async_broadcast::Sender::close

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



## async_broadcast::Sender::inactive_receiver_count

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



## async_broadcast::Sender::set_await_active

*Function*

Specify if sender will wait for active receivers.

If set to `false`, [`Send`] will resolve immediately with a [`SendError`]. Defaults to
`true`.

# Examples

```
# futures_lite::future::block_on(async {
use async_broadcast::broadcast;

let (mut s, mut r) = broadcast::<i32>(2);
s.broadcast(1).await.unwrap();

let _ = r.deactivate();
s.set_await_active(false);
assert!(s.broadcast(2).await.is_err());
# });
```

```rust
fn set_await_active(self: & mut Self, await_active: bool)
```



## async_broadcast::Sender::set_overflow

*Function*

Set overflow mode on the channel.

When overflow mode is set, broadcasting to the channel will succeed even if the channel is
full. It achieves that by removing the oldest message from the channel.

# Examples

```
use async_broadcast::{broadcast, TrySendError, TryRecvError};

let (mut s, mut r) = broadcast::<i32>(2);
s.try_broadcast(1).unwrap();
s.try_broadcast(2).unwrap();
assert_eq!(s.try_broadcast(3), Err(TrySendError::Full(3)));
s.set_overflow(true);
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



## async_broadcast::Sender::try_broadcast

*Function*

Attempts to broadcast a message on the channel.

If the channel is full, this method returns an error unless overflow mode (set through
[`Sender::set_overflow`]) is enabled. If the overflow mode is enabled, it removes the
oldest message from the channel to make room for the new message. The removed message
is returned to the caller.

If the channel is closed, this method returns an error.

# Examples

```
use async_broadcast::{broadcast, TrySendError};

let (s, r) = broadcast(1);

assert_eq!(s.try_broadcast(1), Ok(None));
assert_eq!(s.try_broadcast(2), Err(TrySendError::Full(2)));

drop(r);
assert_eq!(s.try_broadcast(3), Err(TrySendError::Closed(3)));
```

```rust
fn try_broadcast(self: &Self, msg: T) -> Result<Option<T>, TrySendError<T>>
```



