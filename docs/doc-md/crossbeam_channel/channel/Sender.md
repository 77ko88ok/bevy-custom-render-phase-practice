**crossbeam_channel > channel > Sender**

# Module: channel::Sender

## Contents

**Functions**

- [`send`](#send) - Blocks the current thread until a message is sent or the channel is disconnected.
- [`send_timeout`](#send_timeout) - Waits for a message to be sent into the channel, but only for a limited time.
- [`try_send`](#try_send) - Attempts to send a message into the channel without blocking.

---

## crossbeam_channel::channel::Sender::send

*Function*

Blocks the current thread until a message is sent or the channel is disconnected.

If the channel is full and not disconnected, this call will block until the send operation
can proceed. If the channel becomes disconnected, this call will wake up and return an
error. The returned error contains the original message.

If called on a zero-capacity channel, this method will wait for a receive operation to
appear on the other side of the channel.

# Examples

```
use std::thread;
use std::time::Duration;
use crossbeam_channel::{bounded, SendError};

let (s, r) = bounded(1);
assert_eq!(s.send(1), Ok(()));

thread::spawn(move || {
    assert_eq!(r.recv(), Ok(1));
    thread::sleep(Duration::from_secs(1));
    drop(r);
});

assert_eq!(s.send(2), Ok(()));
assert_eq!(s.send(3), Err(SendError(3)));
```

```rust
fn send(self: &Self, msg: T) -> Result<(), SendError<T>>
```



## crossbeam_channel::channel::Sender::send_timeout

*Function*

Waits for a message to be sent into the channel, but only for a limited time.

If the channel is full and not disconnected, this call will block until the send operation
can proceed or the operation times out. If the channel becomes disconnected, this call will
wake up and return an error. The returned error contains the original message. If the
channel is not full and the timeout has already elapsed, the message will still be sent.

If called on a zero-capacity channel, this method will wait for a receive operation to
appear on the other side of the channel.

# Examples

```
use std::thread;
use std::time::Duration;
use crossbeam_channel::{bounded, SendTimeoutError};

let (s, r) = bounded(0);

thread::spawn(move || {
    thread::sleep(Duration::from_secs(1));
    assert_eq!(r.recv(), Ok(2));
    drop(r);
});

assert_eq!(
    s.send_timeout(1, Duration::from_millis(500)),
    Err(SendTimeoutError::Timeout(1)),
);
assert_eq!(
    s.send_timeout(2, Duration::from_secs(1)),
    Ok(()),
);
assert_eq!(
    s.send_timeout(3, Duration::from_millis(500)),
    Err(SendTimeoutError::Disconnected(3)),
);
```

```rust
fn send_timeout(self: &Self, msg: T, timeout: Duration) -> Result<(), SendTimeoutError<T>>
```



## crossbeam_channel::channel::Sender::try_send

*Function*

Attempts to send a message into the channel without blocking.

This method will either send a message into the channel immediately or return an error if
the channel is full or disconnected. The returned error contains the original message.

If called on a zero-capacity channel, this method will send the message only if there
happens to be a receive operation on the other side of the channel at the same time.

# Examples

```
use crossbeam_channel::{bounded, TrySendError};

let (s, r) = bounded(1);

assert_eq!(s.try_send(1), Ok(()));
assert_eq!(s.try_send(2), Err(TrySendError::Full(2)));

drop(r);
assert_eq!(s.try_send(3), Err(TrySendError::Disconnected(3)));
```

```rust
fn try_send(self: &Self, msg: T) -> Result<(), TrySendError<T>>
```



