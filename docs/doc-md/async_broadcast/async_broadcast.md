**async_broadcast**

# Module: async_broadcast

## Contents

**Structs**

- [`InactiveReceiver`](#inactivereceiver) - An inactive  receiver.
- [`Receiver`](#receiver) - The receiving side of a channel.
- [`Recv`](#recv) - A future returned by [`Receiver::recv()`].
- [`Send`](#send) - A future returned by [`Sender::broadcast()`].
- [`SendError`](#senderror) - An error returned from [`Sender::broadcast()`].
- [`Sender`](#sender) - The sending side of the broadcast channel.

**Enums**

- [`RecvError`](#recverror) - An error returned from [`Receiver::recv()`].
- [`TryRecvError`](#tryrecverror) - An error returned from [`Receiver::try_recv()`].
- [`TrySendError`](#trysenderror) - An error returned from [`Sender::try_broadcast()`].

**Functions**

- [`broadcast`](#broadcast) - Create a new broadcast channel.

---

## async_broadcast::InactiveReceiver

*Struct*

An inactive  receiver.

An inactive receiver is a receiver that is unable to receive messages. It's only useful for
keeping a channel open even when no associated active receivers exist.

**Generic Parameters:**
- T

**Methods:**

- `fn activate(self: Self) -> Receiver<T>` - Convert to an activate [`Receiver`].
- `fn activate_cloned(self: &Self) -> Receiver<T>` - Create an activate [`Receiver`] for the associated channel.
- `fn capacity(self: &Self) -> usize` - Returns the channel capacity.
- `fn set_capacity(self: & mut Self, new_cap: usize)` - Set the channel capacity.
- `fn overflow(self: &Self) -> bool` - If overflow mode is enabled on this channel.
- `fn set_overflow(self: & mut Self, overflow: bool)` - Set overflow mode on the channel.
- `fn await_active(self: &Self) -> bool` - If sender will wait for active receivers.
- `fn set_await_active(self: & mut Self, await_active: bool)` - Specify if sender will wait for active receivers.
- `fn close(self: &Self) -> bool` - Closes the channel.
- `fn is_closed(self: &Self) -> bool` - Returns `true` if the channel is closed.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the channel is empty.
- `fn is_full(self: &Self) -> bool` - Returns `true` if the channel is full.
- `fn len(self: &Self) -> usize` - Returns the number of messages in the channel.
- `fn receiver_count(self: &Self) -> usize` - Returns the number of receivers for the channel.
- `fn inactive_receiver_count(self: &Self) -> usize` - Returns the number of inactive receivers for the channel.
- `fn sender_count(self: &Self) -> usize` - Returns the number of senders for the channel.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Drop**
  - `fn drop(self: & mut Self)`



## async_broadcast::Receiver

*Struct*

The receiving side of a channel.

Receivers can be cloned and shared among threads. When all (active) receivers associated with a
channel are dropped, the channel becomes closed. You can deactivate a receiver using
[`Receiver::deactivate`] if you would like the channel to remain open without keeping active
receivers around.

**Generic Parameters:**
- T

**Methods:**

- `fn capacity(self: &Self) -> usize` - Returns the channel capacity.
- `fn set_capacity(self: & mut Self, new_cap: usize)` - Set the channel capacity.
- `fn overflow(self: &Self) -> bool` - If overflow mode is enabled on this channel.
- `fn set_overflow(self: & mut Self, overflow: bool)` - Set overflow mode on the channel.
- `fn await_active(self: &Self) -> bool` - If sender will wait for active receivers.
- `fn set_await_active(self: & mut Self, await_active: bool)` - Specify if sender will wait for active receivers.
- `fn close(self: &Self) -> bool` - Closes the channel.
- `fn is_closed(self: &Self) -> bool` - Returns `true` if the channel is closed.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the channel is empty.
- `fn is_full(self: &Self) -> bool` - Returns `true` if the channel is full.
- `fn len(self: &Self) -> usize` - Returns the number of messages in the channel.
- `fn receiver_count(self: &Self) -> usize` - Returns the number of receivers for the channel.
- `fn inactive_receiver_count(self: &Self) -> usize` - Returns the number of inactive receivers for the channel.
- `fn sender_count(self: &Self) -> usize` - Returns the number of senders for the channel.
- `fn deactivate(self: Self) -> InactiveReceiver<T>` - Downgrade to a [`InactiveReceiver`].
- `fn recv(self: & mut Self) -> Pin<Box<Recv<T>>>` - Receives a message from the channel.
- `fn recv_direct(self: & mut Self) -> Recv<T>` - Receives a message from the channel without pinning the future to the heap.
- `fn try_recv(self: & mut Self) -> Result<T, TryRecvError>` - Attempts to receive a message from the channel.
- `fn recv_blocking(self: & mut Self) -> Result<T, RecvError>` - Receives a message from the channel using the blocking strategy.
- `fn new_sender(self: &Self) -> Sender<T>` - Produce a new Sender for this channel.
- `fn new_receiver(self: &Self) -> Self` - Produce a new Receiver for this channel.
- `fn poll_recv(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<Result<T, RecvError>>>` - A low level poll method that is similar to [`Receiver::recv()`] or

**Trait Implementations:**

- **FusedStream**
  - `fn is_terminated(self: &Self) -> bool`
- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
- **Clone**
  - `fn clone(self: &Self) -> Self` - Produce a clone of this Receiver that has the same messages queued.
- **Drop**
  - `fn drop(self: & mut Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## async_broadcast::Recv

*Struct*

A future returned by [`Receiver::recv()`].

**Generic Parameters:**
- 'a
- T

**Trait Implementations:**

- **Future**
  - `fn poll(self: ::core::pin::Pin<& mut Self>, context: & mut ::core::task::Context) -> ::core::task::Poll<<Self as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## async_broadcast::RecvError

*Enum*

An error returned from [`Receiver::recv()`].

**Variants:**
- `Overflowed(u64)` - The channel has overflowed since the last element was seen.  Future recv operations will
- `Closed` - The channel is empty and closed.

**Traits:** Error, Copy, Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## async_broadcast::Send

*Struct*

A future returned by [`Sender::broadcast()`].

**Generic Parameters:**
- 'a
- T

**Trait Implementations:**

- **Future**
  - `fn poll(self: ::core::pin::Pin<& mut Self>, context: & mut ::core::task::Context) -> ::core::task::Poll<<Self as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## async_broadcast::SendError

*Struct*

An error returned from [`Sender::broadcast()`].

Received because the channel is closed or no active receivers were present while `await-active`
was set to `false` (See [`Sender::set_await_active`] for details).

**Generic Parameters:**
- T

**Tuple Struct**: `(T)`

**Methods:**

- `fn into_inner(self: Self) -> T` - Unwraps the message that couldn't be sent.

**Traits:** Eq, Error, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## async_broadcast::Sender

*Struct*

The sending side of the broadcast channel.

Senders can be cloned and shared among threads. When all senders associated with a channel are
dropped, the channel becomes closed.

The channel can also be closed manually by calling [`Sender::close()`].

**Generic Parameters:**
- T

**Methods:**

- `fn capacity(self: &Self) -> usize` - Returns the channel capacity.
- `fn set_capacity(self: & mut Self, new_cap: usize)` - Set the channel capacity.
- `fn overflow(self: &Self) -> bool` - If overflow mode is enabled on this channel.
- `fn set_overflow(self: & mut Self, overflow: bool)` - Set overflow mode on the channel.
- `fn await_active(self: &Self) -> bool` - If sender will wait for active receivers.
- `fn set_await_active(self: & mut Self, await_active: bool)` - Specify if sender will wait for active receivers.
- `fn close(self: &Self) -> bool` - Closes the channel.
- `fn is_closed(self: &Self) -> bool` - Returns `true` if the channel is closed.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the channel is empty.
- `fn is_full(self: &Self) -> bool` - Returns `true` if the channel is full.
- `fn len(self: &Self) -> usize` - Returns the number of messages in the channel.
- `fn receiver_count(self: &Self) -> usize` - Returns the number of receivers for the channel.
- `fn inactive_receiver_count(self: &Self) -> usize` - Returns the number of inactive receivers for the channel.
- `fn sender_count(self: &Self) -> usize` - Returns the number of senders for the channel.
- `fn new_receiver(self: &Self) -> Receiver<T>` - Produce a new Receiver for this channel.
- `fn broadcast(self: &Self, msg: T) -> Pin<Box<Send<T>>>` - Broadcasts a message on the channel.
- `fn broadcast_direct(self: &Self, msg: T) -> Send<T>` - Broadcasts a message on the channel without pinning the future to the heap.
- `fn try_broadcast(self: &Self, msg: T) -> Result<Option<T>, TrySendError<T>>` - Attempts to broadcast a message on the channel.
- `fn broadcast_blocking(self: &Self, msg: T) -> Result<Option<T>, SendError<T>>` - Broadcasts a message on the channel using the blocking strategy.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Drop**
  - `fn drop(self: & mut Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## async_broadcast::TryRecvError

*Enum*

An error returned from [`Receiver::try_recv()`].

**Variants:**
- `Overflowed(u64)` - The channel has overflowed since the last element was seen.  Future recv operations will
- `Empty` - The channel is empty but not closed.
- `Closed` - The channel is empty and closed.

**Methods:**

- `fn is_empty(self: &Self) -> bool` - Returns `true` if the channel is empty but not closed.
- `fn is_closed(self: &Self) -> bool` - Returns `true` if the channel is empty and closed.
- `fn is_overflowed(self: &Self) -> bool` - Returns `true` if this error indicates the receiver missed messages.

**Traits:** Error, Copy, Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## async_broadcast::TrySendError

*Enum*

An error returned from [`Sender::try_broadcast()`].

**Generic Parameters:**
- T

**Variants:**
- `Full(T)` - The channel is full but not closed.
- `Closed(T)` - The channel is closed.
- `Inactive(T)` - There are currently no active receivers, only inactive ones.

**Methods:**

- `fn into_inner(self: Self) -> T` - Unwraps the message that couldn't be sent.
- `fn is_full(self: &Self) -> bool` - Returns `true` if the channel is full but not closed.
- `fn is_closed(self: &Self) -> bool` - Returns `true` if the channel is closed.
- `fn is_disconnected(self: &Self) -> bool` - Returns `true` if there are currently no active receivers, only inactive ones.

**Traits:** Error, Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## async_broadcast::broadcast

*Function*

Create a new broadcast channel.

The created channel has space to hold at most `cap` messages at a time.

# Panics

Capacity must be a positive number. If `cap` is zero, this function will panic.

# Examples

```
# futures_lite::future::block_on(async {
use async_broadcast::{broadcast, TryRecvError, TrySendError};

let (s, mut r1) = broadcast(1);
let mut r2 = r1.clone();

assert_eq!(s.broadcast(10).await, Ok(None));
assert_eq!(s.try_broadcast(20), Err(TrySendError::Full(20)));

assert_eq!(r1.recv().await, Ok(10));
assert_eq!(r2.recv().await, Ok(10));
assert_eq!(r1.try_recv(), Err(TryRecvError::Empty));
assert_eq!(r2.try_recv(), Err(TryRecvError::Empty));
# });
```

```rust
fn broadcast<T>(cap: usize) -> (Sender<T>, Receiver<T>)
```



