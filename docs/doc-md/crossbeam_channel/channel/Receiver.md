**crossbeam_channel > channel > Receiver**

# Module: channel::Receiver

## Contents

**Functions**

- [`iter`](#iter) - A blocking iterator over messages in the channel.
- [`recv`](#recv) - Blocks the current thread until a message is received or the channel is empty and
- [`recv_timeout`](#recv_timeout) - Waits for a message to be received from the channel, but only for a limited time.
- [`try_iter`](#try_iter) - A non-blocking iterator over messages in the channel.
- [`try_recv`](#try_recv) - Attempts to receive a message from the channel without blocking.

---

## crossbeam_channel::channel::Receiver::iter

*Function*

A blocking iterator over messages in the channel.

Each call to [`next`] blocks waiting for the next message and then returns it. However, if
the channel becomes empty and disconnected, it returns [`None`] without blocking.

[`next`]: Iterator::next

# Examples

```
use std::thread;
use crossbeam_channel::unbounded;

let (s, r) = unbounded();

thread::spawn(move || {
    s.send(1).unwrap();
    s.send(2).unwrap();
    s.send(3).unwrap();
    drop(s); // Disconnect the channel.
});

// Collect all messages from the channel.
// Note that the call to `collect` blocks until the sender is dropped.
let v: Vec<_> = r.iter().collect();

assert_eq!(v, [1, 2, 3]);
```

```rust
fn iter(self: &Self) -> Iter<T>
```



## crossbeam_channel::channel::Receiver::recv

*Function*

Blocks the current thread until a message is received or the channel is empty and
disconnected.

If the channel is empty and not disconnected, this call will block until the receive
operation can proceed. If the channel is empty and becomes disconnected, this call will
wake up and return an error.

If called on a zero-capacity channel, this method will wait for a send operation to appear
on the other side of the channel.

# Examples

```
use std::thread;
use std::time::Duration;
use crossbeam_channel::{unbounded, RecvError};

let (s, r) = unbounded();

thread::spawn(move || {
    thread::sleep(Duration::from_secs(1));
    s.send(5).unwrap();
    drop(s);
});

assert_eq!(r.recv(), Ok(5));
assert_eq!(r.recv(), Err(RecvError));
```

```rust
fn recv(self: &Self) -> Result<T, RecvError>
```



## crossbeam_channel::channel::Receiver::recv_timeout

*Function*

Waits for a message to be received from the channel, but only for a limited time.

If the channel is empty and not disconnected, this call will block until the receive
operation can proceed or the operation times out. If the channel is empty and becomes
disconnected, this call will wake up and return an error. If the channel is non-empty
and the timeout has already elapsed, the next message in the channel will be returned.

If called on a zero-capacity channel, this method will wait for a send operation to appear
on the other side of the channel.

# Examples

```
use std::thread;
use std::time::Duration;
use crossbeam_channel::{unbounded, RecvTimeoutError};

let (s, r) = unbounded();

thread::spawn(move || {
    thread::sleep(Duration::from_secs(1));
    s.send(5).unwrap();
    drop(s);
});

assert_eq!(
    r.recv_timeout(Duration::from_millis(500)),
    Err(RecvTimeoutError::Timeout),
);
assert_eq!(
    r.recv_timeout(Duration::from_secs(1)),
    Ok(5),
);
assert_eq!(
    r.recv_timeout(Duration::from_secs(1)),
    Err(RecvTimeoutError::Disconnected),
);
```

```rust
fn recv_timeout(self: &Self, timeout: Duration) -> Result<T, RecvTimeoutError>
```



## crossbeam_channel::channel::Receiver::try_iter

*Function*

A non-blocking iterator over messages in the channel.

Each call to [`next`] returns a message if there is one ready to be received. The iterator
never blocks waiting for the next message.

[`next`]: Iterator::next

# Examples

```
use std::thread;
use std::time::Duration;
use crossbeam_channel::unbounded;

let (s, r) = unbounded::<i32>();

thread::spawn(move || {
    s.send(1).unwrap();
    thread::sleep(Duration::from_secs(1));
    s.send(2).unwrap();
    thread::sleep(Duration::from_secs(2));
    s.send(3).unwrap();
});

thread::sleep(Duration::from_secs(2));

// Collect all messages from the channel without blocking.
// The third message hasn't been sent yet so we'll collect only the first two.
let v: Vec<_> = r.try_iter().collect();

assert_eq!(v, [1, 2]);
```

```rust
fn try_iter(self: &Self) -> TryIter<T>
```



## crossbeam_channel::channel::Receiver::try_recv

*Function*

Attempts to receive a message from the channel without blocking.

This method will either receive a message from the channel immediately or return an error
if the channel is empty.

If called on a zero-capacity channel, this method will receive a message only if there
happens to be a send operation on the other side of the channel at the same time.

# Examples

```
use crossbeam_channel::{unbounded, TryRecvError};

let (s, r) = unbounded();
assert_eq!(r.try_recv(), Err(TryRecvError::Empty));

s.send(5).unwrap();
drop(s);

assert_eq!(r.try_recv(), Ok(5));
assert_eq!(r.try_recv(), Err(TryRecvError::Disconnected));
```

```rust
fn try_recv(self: &Self) -> Result<T, TryRecvError>
```



