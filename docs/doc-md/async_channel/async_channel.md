**async_channel**

# Module: async_channel

## Contents

**Structs**

- [`Closed`](#closed) - A future returned by [`Sender::closed()`].
- [`Receiver`](#receiver) - The receiving side of a channel.
- [`Recv`](#recv) - A future returned by [`Receiver::recv()`].
- [`RecvError`](#recverror) - An error returned from [`Receiver::recv()`].
- [`Send`](#send) - A future returned by [`Sender::send()`].
- [`SendError`](#senderror) - An error returned from [`Sender::send()`].
- [`Sender`](#sender) - The sending side of a channel.
- [`WeakReceiver`](#weakreceiver) - A [`Receiver`] that does not prevent the channel from being closed.
- [`WeakSender`](#weaksender) - A [`Sender`] that does not prevent the channel from being closed.

**Enums**

- [`TryRecvError`](#tryrecverror) - An error returned from [`Receiver::try_recv()`].
- [`TrySendError`](#trysenderror) - An error returned from [`Sender::try_send()`].

**Functions**

- [`bounded`](#bounded) - Creates a bounded channel.
- [`unbounded`](#unbounded) - Creates an unbounded channel.

---

## async_channel::Closed

*Struct*

A future returned by [`Sender::closed()`].

**Generic Parameters:**
- 'a
- T

**Trait Implementations:**

- **Future**
  - `fn poll(self: ::core::pin::Pin<& mut Self>, context: & mut ::core::task::Context) -> ::core::task::Poll<<Self as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## async_channel::Receiver

*Struct*

The receiving side of a channel.

Receivers can be cloned and shared among threads. When all receivers associated with a channel
are dropped, the channel becomes closed.

The channel can also be closed manually by calling [`Receiver::close()`].

Receivers implement the [`Stream`] trait.

**Generic Parameters:**
- T

**Methods:**

- `fn try_recv(self: &Self) -> Result<T, TryRecvError>` - Attempts to receive a message from the channel.
- `fn recv(self: &Self) -> Recv<T>` - Receives a message from the channel.
- `fn recv_blocking(self: &Self) -> Result<T, RecvError>` - Receives a message from the channel using the blocking strategy.
- `fn close(self: &Self) -> bool` - Closes the channel.
- `fn is_closed(self: &Self) -> bool` - Returns `true` if the channel is closed.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the channel is empty.
- `fn is_full(self: &Self) -> bool` - Returns `true` if the channel is full.
- `fn len(self: &Self) -> usize` - Returns the number of messages in the channel.
- `fn capacity(self: &Self) -> Option<usize>` - Returns the channel capacity if it's bounded.
- `fn receiver_count(self: &Self) -> usize` - Returns the number of receivers for the channel.
- `fn sender_count(self: &Self) -> usize` - Returns the number of senders for the channel.
- `fn downgrade(self: &Self) -> WeakReceiver<T>` - Downgrade the receiver to a weak reference.
- `fn same_channel(self: &Self, other: &Receiver<T>) -> bool` - Returns whether the receivers belong to the same channel.

**Trait Implementations:**

- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
- **Clone**
  - `fn clone(self: &Self) -> Receiver<T>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Drop**
  - `fn drop(self: & mut Self)`
- **FusedStream**
  - `fn is_terminated(self: &Self) -> bool`



## async_channel::Recv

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



## async_channel::RecvError

*Struct*

An error returned from [`Receiver::recv()`].

Received because the channel is empty and closed.

**Unit Struct**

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



## async_channel::Send

*Struct*

A future returned by [`Sender::send()`].

**Generic Parameters:**
- 'a
- T

**Trait Implementations:**

- **Future**
  - `fn poll(self: ::core::pin::Pin<& mut Self>, context: & mut ::core::task::Context) -> ::core::task::Poll<<Self as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## async_channel::SendError

*Struct*

An error returned from [`Sender::send()`].

Received because the channel is closed.

**Generic Parameters:**
- T

**Tuple Struct**: `(T)`

**Methods:**

- `fn into_inner(self: Self) -> T` - Unwraps the message that couldn't be sent.

**Traits:** Error, Copy, Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## async_channel::Sender

*Struct*

The sending side of a channel.

Senders can be cloned and shared among threads. When all senders associated with a channel are
dropped, the channel becomes closed.

The channel can also be closed manually by calling [`Sender::close()`].

**Generic Parameters:**
- T

**Methods:**

- `fn try_send(self: &Self, msg: T) -> Result<(), TrySendError<T>>` - Attempts to send a message into the channel.
- `fn send(self: &Self, msg: T) -> Send<T>` - Sends a message into the channel.
- `fn closed(self: &Self) -> Closed<T>` - Completes when all receivers have dropped.
- `fn send_blocking(self: &Self, msg: T) -> Result<(), SendError<T>>` - Sends a message into this channel using the blocking strategy.
- `fn force_send(self: &Self, msg: T) -> Result<Option<T>, SendError<T>>` - Forcefully push a message into this channel.
- `fn close(self: &Self) -> bool` - Closes the channel.
- `fn is_closed(self: &Self) -> bool` - Returns `true` if the channel is closed.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the channel is empty.
- `fn is_full(self: &Self) -> bool` - Returns `true` if the channel is full.
- `fn len(self: &Self) -> usize` - Returns the number of messages in the channel.
- `fn capacity(self: &Self) -> Option<usize>` - Returns the channel capacity if it's bounded.
- `fn receiver_count(self: &Self) -> usize` - Returns the number of receivers for the channel.
- `fn sender_count(self: &Self) -> usize` - Returns the number of senders for the channel.
- `fn downgrade(self: &Self) -> WeakSender<T>` - Downgrade the sender to a weak reference.
- `fn same_channel(self: &Self, other: &Sender<T>) -> bool` - Returns whether the senders belong to the same channel.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Sender<T>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Drop**
  - `fn drop(self: & mut Self)`



## async_channel::TryRecvError

*Enum*

An error returned from [`Receiver::try_recv()`].

**Variants:**
- `Empty` - The channel is empty but not closed.
- `Closed` - The channel is empty and closed.

**Methods:**

- `fn is_empty(self: &Self) -> bool` - Returns `true` if the channel is empty but not closed.
- `fn is_closed(self: &Self) -> bool` - Returns `true` if the channel is empty and closed.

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



## async_channel::TrySendError

*Enum*

An error returned from [`Sender::try_send()`].

**Generic Parameters:**
- T

**Variants:**
- `Full(T)` - The channel is full but not closed.
- `Closed(T)` - The channel is closed.

**Methods:**

- `fn into_inner(self: Self) -> T` - Unwraps the message that couldn't be sent.
- `fn is_full(self: &Self) -> bool` - Returns `true` if the channel is full but not closed.
- `fn is_closed(self: &Self) -> bool` - Returns `true` if the channel is closed.

**Traits:** Error, Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## async_channel::WeakReceiver

*Struct*

A [`Receiver`] that does not prevent the channel from being closed.

This is created through the [`Receiver::downgrade`] method. In order to use it, it needs
to be upgraded into a [`Receiver`] through the `upgrade` method.

**Generic Parameters:**
- T

**Methods:**

- `fn upgrade(self: &Self) -> Option<Receiver<T>>` - Upgrade the [`WeakReceiver`] into a [`Receiver`].

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## async_channel::WeakSender

*Struct*

A [`Sender`] that does not prevent the channel from being closed.

This is created through the [`Sender::downgrade`] method. In order to use it, it needs
to be upgraded into a [`Sender`] through the `upgrade` method.

**Generic Parameters:**
- T

**Methods:**

- `fn upgrade(self: &Self) -> Option<Sender<T>>` - Upgrade the [`WeakSender`] into a [`Sender`].

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## async_channel::bounded

*Function*

Creates a bounded channel.

The created channel has space to hold at most `cap` messages at a time.

# Panics

Capacity must be a positive number. If `cap` is zero, this function will panic.

# Examples

```
# futures_lite::future::block_on(async {
use async_channel::{bounded, TryRecvError, TrySendError};

let (s, r) = bounded(1);

assert_eq!(s.send(10).await, Ok(()));
assert_eq!(s.try_send(20), Err(TrySendError::Full(20)));

assert_eq!(r.recv().await, Ok(10));
assert_eq!(r.try_recv(), Err(TryRecvError::Empty));
# });
```

```rust
fn bounded<T>(cap: usize) -> (Sender<T>, Receiver<T>)
```



## async_channel::unbounded

*Function*

Creates an unbounded channel.

The created channel can hold an unlimited number of messages.

# Examples

```
# futures_lite::future::block_on(async {
use async_channel::{unbounded, TryRecvError};

let (s, r) = unbounded();

assert_eq!(s.send(10).await, Ok(()));
assert_eq!(s.send(20).await, Ok(()));

assert_eq!(r.recv().await, Ok(10));
assert_eq!(r.recv().await, Ok(20));
assert_eq!(r.try_recv(), Err(TryRecvError::Empty));
# });
```

```rust
fn unbounded<T>() -> (Sender<T>, Receiver<T>)
```



