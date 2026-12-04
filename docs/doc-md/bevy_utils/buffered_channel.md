**bevy_utils > buffered_channel**

# Module: buffered_channel

## Contents

**Structs**

- [`BufferedChannel`](#bufferedchannel) - An asynchronous MPSC channel that buffers messages and reuses allocations with thread locals.
- [`BufferedReceiver`](#bufferedreceiver) - A wrapper around a [`Receiver`] that returns [`RecycledVec`]s to automatically return
- [`BufferedSender`](#bufferedsender) - A [`BufferedChannel`] sender that buffers messages locally, flushing it when the sender is
- [`RecycledVec`](#recycledvec) - A wrapper around a `Vec<T>` that automatically returns it to the [`BufferedChannel`]'s pool when

---

## bevy_utils::buffered_channel::BufferedChannel

*Struct*

An asynchronous MPSC channel that buffers messages and reuses allocations with thread locals.

This is a building block for efficient parallel worker tasks.

Cache this channel in a system's `Local` to reuse allocated memory.

This is faster than sending each message individually into a channel when communicating between
tasks. Unlike `Parallel`, this allows you to execute a consuming task while producing tasks are
concurrently sending data into the channel, enabling you to run a serial processing consumer
at the same time as many parallel processing producers.

**Generic Parameters:**
- T

**Fields:**
- `chunk_size: usize` - The minimum length of a `Vec` of buffered data before it is sent through the channel.

**Methods:**

- `fn unbounded(self: &Self) -> (BufferedReceiver<T>, BufferedSender<T>)` - Create an unbounded channel and return the receiver and sender.
- `fn bounded(self: &Self, cap: usize) -> (BufferedReceiver<T>, BufferedSender<T>)` - Create a bounded channel and return the receiver and sender.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_utils::buffered_channel::BufferedReceiver

*Struct*

A wrapper around a [`Receiver`] that returns [`RecycledVec`]s to automatically return
buffers to the [`BufferedChannel`] pool.

**Generic Parameters:**
- 'a
- T

**Methods:**

- `fn recv(self: &Self) -> Result<RecycledVec<T>, async_channel::RecvError>` - Receive a message asynchronously.
- `fn recv_blocking(self: &Self) -> Result<RecycledVec<T>, async_channel::RecvError>` - Receive a message blocking.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_utils::buffered_channel::BufferedSender

*Struct*

A [`BufferedChannel`] sender that buffers messages locally, flushing it when the sender is
dropped or [`BufferedChannel::chunk_size`] is reached.

**Generic Parameters:**
- 'a
- T

**Methods:**

- `fn send(self: & mut Self, msg: T) -> Result<(), async_channel::SendError<Vec<T>>>` - Send a message asynchronously.
- `fn send_blocking(self: & mut Self, msg: T) -> Result<(), async_channel::SendError<Vec<T>>>` - Send an item blocking.
- `fn flush(self: & mut Self)` - Flush any remaining messages in the local buffer, sending them into the channel.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Drop**
  - `fn drop(self: & mut Self)`



## bevy_utils::buffered_channel::RecycledVec

*Struct*

A wrapper around a `Vec<T>` that automatically returns it to the [`BufferedChannel`]'s pool when
dropped.

**Generic Parameters:**
- 'a
- T

**Methods:**

- `fn drain(self: & mut Self) -> alloc::vec::Drain<T>` - Drains the elements from the buffer as an iterator, keeping the allocation

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



