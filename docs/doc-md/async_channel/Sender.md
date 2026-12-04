**async_channel > Sender**

# Module: Sender

## Contents

**Functions**

- [`close`](#close) - Closes the channel.
- [`closed`](#closed) - Completes when all receivers have dropped.
- [`downgrade`](#downgrade) - Downgrade the sender to a weak reference.
- [`send`](#send) - Sends a message into the channel.
- [`try_send`](#try_send) - Attempts to send a message into the channel.

---

## async_channel::Sender::close

*Function*

Closes the channel.

Returns `true` if this call has closed the channel and it was not closed already.

The remaining messages can still be received.

# Examples

```
# futures_lite::future::block_on(async {
use async_channel::{unbounded, RecvError};

let (s, r) = unbounded();
assert_eq!(s.send(1).await, Ok(()));
assert!(s.close());

assert_eq!(r.recv().await, Ok(1));
assert_eq!(r.recv().await, Err(RecvError));
# });
```

```rust
fn close(self: &Self) -> bool
```



## async_channel::Sender::closed

*Function*

Completes when all receivers have dropped.

This allows the producers to get notified when interest in the produced values is canceled and immediately stop doing work.

# Examples

```
# futures_lite::future::block_on(async {
use async_channel::{unbounded, SendError};

let (s, r) = unbounded::<i32>();
drop(r);
s.closed().await;
# });
```

```rust
fn closed(self: &Self) -> Closed<T>
```



## async_channel::Sender::downgrade

*Function*

Downgrade the sender to a weak reference.

```rust
fn downgrade(self: &Self) -> WeakSender<T>
```



## async_channel::Sender::send

*Function*

Sends a message into the channel.

If the channel is full, this method waits until there is space for a message.

If the channel is closed, this method returns an error.

# Examples

```
# futures_lite::future::block_on(async {
use async_channel::{unbounded, SendError};

let (s, r) = unbounded();

assert_eq!(s.send(1).await, Ok(()));
drop(r);
assert_eq!(s.send(2).await, Err(SendError(2)));
# });
```

```rust
fn send(self: &Self, msg: T) -> Send<T>
```



## async_channel::Sender::try_send

*Function*

Attempts to send a message into the channel.

If the channel is full or closed, this method returns an error.

# Examples

```
use async_channel::{bounded, TrySendError};

let (s, r) = bounded(1);

assert_eq!(s.try_send(1), Ok(()));
assert_eq!(s.try_send(2), Err(TrySendError::Full(2)));

drop(r);
assert_eq!(s.try_send(3), Err(TrySendError::Closed(3)));
```

```rust
fn try_send(self: &Self, msg: T) -> Result<(), TrySendError<T>>
```



