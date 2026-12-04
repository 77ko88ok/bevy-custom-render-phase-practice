**async_channel > Receiver**

# Module: Receiver

## Contents

**Functions**

- [`close`](#close) - Closes the channel.
- [`downgrade`](#downgrade) - Downgrade the receiver to a weak reference.
- [`recv`](#recv) - Receives a message from the channel.
- [`try_recv`](#try_recv) - Attempts to receive a message from the channel.

---

## async_channel::Receiver::close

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

assert!(r.close());
assert_eq!(r.recv().await, Ok(1));
assert_eq!(r.recv().await, Err(RecvError));
# });
```

```rust
fn close(self: &Self) -> bool
```



## async_channel::Receiver::downgrade

*Function*

Downgrade the receiver to a weak reference.

```rust
fn downgrade(self: &Self) -> WeakReceiver<T>
```



## async_channel::Receiver::recv

*Function*

Receives a message from the channel.

If the channel is empty, this method waits until there is a message.

If the channel is closed, this method receives a message or returns an error if there are
no more messages.

# Examples

```
# futures_lite::future::block_on(async {
use async_channel::{unbounded, RecvError};

let (s, r) = unbounded();

assert_eq!(s.send(1).await, Ok(()));
drop(s);

assert_eq!(r.recv().await, Ok(1));
assert_eq!(r.recv().await, Err(RecvError));
# });
```

```rust
fn recv(self: &Self) -> Recv<T>
```



## async_channel::Receiver::try_recv

*Function*

Attempts to receive a message from the channel.

If the channel is empty, or empty and closed, this method returns an error.

# Examples

```
# futures_lite::future::block_on(async {
use async_channel::{unbounded, TryRecvError};

let (s, r) = unbounded();
assert_eq!(s.send(1).await, Ok(()));

assert_eq!(r.try_recv(), Ok(1));
assert_eq!(r.try_recv(), Err(TryRecvError::Empty));

drop(s);
assert_eq!(r.try_recv(), Err(TryRecvError::Closed));
# });
```

```rust
fn try_recv(self: &Self) -> Result<T, TryRecvError>
```



