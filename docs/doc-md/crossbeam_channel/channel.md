**crossbeam_channel > channel**

# Module: channel

## Contents

**Structs**

- [`IntoIter`](#intoiter) - A blocking iterator over messages in a channel.
- [`Iter`](#iter) - A blocking iterator over messages in a channel.
- [`Receiver`](#receiver) - The receiving side of a channel.
- [`Sender`](#sender) - The sending side of a channel.
- [`TryIter`](#tryiter) - A non-blocking iterator over messages in a channel.

**Functions**

- [`after`](#after) - Creates a receiver that delivers a message after a certain duration of time.
- [`at`](#at) - Creates a receiver that delivers a message at a certain instant in time.
- [`bounded`](#bounded) - Creates a channel of bounded capacity.
- [`never`](#never) - Creates a receiver that never delivers messages.
- [`tick`](#tick) - Creates a receiver that delivers messages periodically.
- [`unbounded`](#unbounded) - Creates a channel of unbounded capacity.

---

## crossbeam_channel::channel::IntoIter

*Struct*

A blocking iterator over messages in a channel.

Each call to [`next`] blocks waiting for the next message and then returns it. However, if the
channel becomes empty and disconnected, it returns [`None`] without blocking.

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
let v: Vec<_> = r.into_iter().collect();

assert_eq!(v, [1, 2, 3]);
```

**Generic Parameters:**
- T

**Traits:** FusedIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## crossbeam_channel::channel::Iter

*Struct*

A blocking iterator over messages in a channel.

Each call to [`next`] blocks waiting for the next message and then returns it. However, if the
channel becomes empty and disconnected, it returns [`None`] without blocking.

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

**Generic Parameters:**
- 'a
- T

**Traits:** FusedIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## crossbeam_channel::channel::Receiver

*Struct*

The receiving side of a channel.

# Examples

```
use std::thread;
use std::time::Duration;
use crossbeam_channel::unbounded;

let (s, r) = unbounded();

thread::spawn(move || {
    let _ = s.send(1);
    thread::sleep(Duration::from_secs(1));
    let _ = s.send(2);
});

assert_eq!(r.recv(), Ok(1)); // Received immediately.
assert_eq!(r.recv(), Ok(2)); // Received after 1 second.
```

**Generic Parameters:**
- T

**Methods:**

- `fn try_recv(self: &Self) -> Result<T, TryRecvError>` - Attempts to receive a message from the channel without blocking.
- `fn recv(self: &Self) -> Result<T, RecvError>` - Blocks the current thread until a message is received or the channel is empty and
- `fn recv_timeout(self: &Self, timeout: Duration) -> Result<T, RecvTimeoutError>` - Waits for a message to be received from the channel, but only for a limited time.
- `fn recv_deadline(self: &Self, deadline: Instant) -> Result<T, RecvTimeoutError>` - Waits for a message to be received from the channel, but only before a given deadline.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the channel is empty.
- `fn is_full(self: &Self) -> bool` - Returns `true` if the channel is full.
- `fn len(self: &Self) -> usize` - Returns the number of messages in the channel.
- `fn capacity(self: &Self) -> Option<usize>` - If the channel is bounded, returns its capacity.
- `fn iter(self: &Self) -> Iter<T>` - A blocking iterator over messages in the channel.
- `fn try_iter(self: &Self) -> TryIter<T>` - A non-blocking iterator over messages in the channel.
- `fn same_channel(self: &Self, other: &Receiver<T>) -> bool` - Returns `true` if receivers belong to the same channel.

**Traits:** Send, Sync

**Trait Implementations:**

- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Drop**
  - `fn drop(self: & mut Self)`
- **SelectHandle**
  - `fn try_select(self: &Self, token: & mut Token) -> bool`
  - `fn deadline(self: &Self) -> Option<Instant>`
  - `fn register(self: &Self, oper: Operation, cx: &Context) -> bool`
  - `fn unregister(self: &Self, oper: Operation)`
  - `fn accept(self: &Self, token: & mut Token, cx: &Context) -> bool`
  - `fn is_ready(self: &Self) -> bool`
  - `fn watch(self: &Self, oper: Operation, cx: &Context) -> bool`
  - `fn unwatch(self: &Self, oper: Operation)`



## crossbeam_channel::channel::Sender

*Struct*

The sending side of a channel.

# Examples

```
use std::thread;
use crossbeam_channel::unbounded;

let (s1, r) = unbounded();
let s2 = s1.clone();

thread::spawn(move || s1.send(1).unwrap());
thread::spawn(move || s2.send(2).unwrap());

let msg1 = r.recv().unwrap();
let msg2 = r.recv().unwrap();

assert_eq!(msg1 + msg2, 3);
```

**Generic Parameters:**
- T

**Methods:**

- `fn try_send(self: &Self, msg: T) -> Result<(), TrySendError<T>>` - Attempts to send a message into the channel without blocking.
- `fn send(self: &Self, msg: T) -> Result<(), SendError<T>>` - Blocks the current thread until a message is sent or the channel is disconnected.
- `fn send_timeout(self: &Self, msg: T, timeout: Duration) -> Result<(), SendTimeoutError<T>>` - Waits for a message to be sent into the channel, but only for a limited time.
- `fn send_deadline(self: &Self, msg: T, deadline: Instant) -> Result<(), SendTimeoutError<T>>` - Waits for a message to be sent into the channel, but only until a given deadline.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the channel is empty.
- `fn is_full(self: &Self) -> bool` - Returns `true` if the channel is full.
- `fn len(self: &Self) -> usize` - Returns the number of messages in the channel.
- `fn capacity(self: &Self) -> Option<usize>` - If the channel is bounded, returns its capacity.
- `fn same_channel(self: &Self, other: &Sender<T>) -> bool` - Returns `true` if senders belong to the same channel.

**Traits:** Sync, Send

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SelectHandle**
  - `fn try_select(self: &Self, token: & mut Token) -> bool`
  - `fn deadline(self: &Self) -> Option<Instant>`
  - `fn register(self: &Self, oper: Operation, cx: &Context) -> bool`
  - `fn unregister(self: &Self, oper: Operation)`
  - `fn accept(self: &Self, token: & mut Token, cx: &Context) -> bool`
  - `fn is_ready(self: &Self) -> bool`
  - `fn watch(self: &Self, oper: Operation, cx: &Context) -> bool`
  - `fn unwatch(self: &Self, oper: Operation)`
- **Drop**
  - `fn drop(self: & mut Self)`



## crossbeam_channel::channel::TryIter

*Struct*

A non-blocking iterator over messages in a channel.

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

**Generic Parameters:**
- 'a
- T

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## crossbeam_channel::channel::after

*Function*

Creates a receiver that delivers a message after a certain duration of time.

The channel is bounded with capacity of 1 and never gets disconnected. Exactly one message will
be sent into the channel after `duration` elapses. The message is the instant at which it is
sent.

# Examples

Using an `after` channel for timeouts:

```
use std::time::Duration;
use crossbeam_channel::{after, select, unbounded};

let (s, r) = unbounded::<i32>();
let timeout = Duration::from_millis(100);

select! {
    recv(r) -> msg => println!("received {:?}", msg),
    recv(after(timeout)) -> _ => println!("timed out"),
}
```

When the message gets sent:

```
use std::thread;
use std::time::{Duration, Instant};
use crossbeam_channel::after;

// Converts a number of milliseconds into a `Duration`.
let ms = |ms| Duration::from_millis(ms);

// Returns `true` if `a` and `b` are very close `Instant`s.
let eq = |a, b| a + ms(60) > b && b + ms(60) > a;

let start = Instant::now();
let r = after(ms(100));

thread::sleep(ms(500));

// This message was sent 100 ms from the start and received 500 ms from the start.
assert!(eq(r.recv().unwrap(), start + ms(100)));
assert!(eq(Instant::now(), start + ms(500)));
```

```rust
fn after(duration: std::time::Duration) -> Receiver<std::time::Instant>
```



## crossbeam_channel::channel::at

*Function*

Creates a receiver that delivers a message at a certain instant in time.

The channel is bounded with capacity of 1 and never gets disconnected. Exactly one message will
be sent into the channel at the moment in time `when`. The message is the instant at which it
is sent, which is the same as `when`. If `when` is in the past, the message will be delivered
instantly to the receiver.

# Examples

Using an `at` channel for timeouts:

```
use std::time::{Instant, Duration};
use crossbeam_channel::{at, select, unbounded};

let (s, r) = unbounded::<i32>();
let deadline = Instant::now() + Duration::from_millis(500);

select! {
    recv(r) -> msg => println!("received {:?}", msg),
    recv(at(deadline)) -> _ => println!("timed out"),
}
```

When the message gets sent:

```
use std::time::{Duration, Instant};
use crossbeam_channel::at;

// Converts a number of milliseconds into a `Duration`.
let ms = |ms| Duration::from_millis(ms);

let start = Instant::now();
let end = start + ms(100);

let r = at(end);

// This message was sent 100 ms from the start
assert_eq!(r.recv().unwrap(), end);
assert!(Instant::now() > start + ms(100));
```

```rust
fn at(when: std::time::Instant) -> Receiver<std::time::Instant>
```



## crossbeam_channel::channel::bounded

*Function*

Creates a channel of bounded capacity.

This channel has a buffer that can hold at most `cap` messages at a time.

A special case is zero-capacity channel, which cannot hold any messages. Instead, send and
receive operations must appear at the same time in order to pair up and pass the message over.

# Examples

A channel of capacity 1:

```
use std::thread;
use std::time::Duration;
use crossbeam_channel::bounded;

let (s, r) = bounded(1);

// This call returns immediately because there is enough space in the channel.
s.send(1).unwrap();

thread::spawn(move || {
    // This call blocks the current thread because the channel is full.
    // It will be able to complete only after the first message is received.
    s.send(2).unwrap();
});

thread::sleep(Duration::from_secs(1));
assert_eq!(r.recv(), Ok(1));
assert_eq!(r.recv(), Ok(2));
```

A zero-capacity channel:

```
use std::thread;
use std::time::Duration;
use crossbeam_channel::bounded;

let (s, r) = bounded(0);

thread::spawn(move || {
    // This call blocks the current thread until a receive operation appears
    // on the other side of the channel.
    s.send(1).unwrap();
});

thread::sleep(Duration::from_secs(1));
assert_eq!(r.recv(), Ok(1));
```
# Panics

Panics if `cap` is too large to initialize the bounded channel.

```rust
fn bounded<T>(cap: usize) -> (Sender<T>, Receiver<T>)
```



## crossbeam_channel::channel::never

*Function*

Creates a receiver that never delivers messages.

The channel is bounded with capacity of 0 and never gets disconnected.

# Examples

Using a `never` channel to optionally add a timeout to [`select!`]:

[`select!`]: crate::select!

```
use std::thread;
use std::time::Duration;
use crossbeam_channel::{after, select, never, unbounded};

let (s, r) = unbounded();

thread::spawn(move || {
    thread::sleep(Duration::from_secs(1));
    s.send(1).unwrap();
});

// Suppose this duration can be a `Some` or a `None`.
let duration = Some(Duration::from_millis(100));

// Create a channel that times out after the specified duration.
let timeout = duration
    .map(|d| after(d))
    .unwrap_or(never());

select! {
    recv(r) -> msg => assert_eq!(msg, Ok(1)),
    recv(timeout) -> _ => println!("timed out"),
}
```

```rust
fn never<T>() -> Receiver<T>
```



## crossbeam_channel::channel::tick

*Function*

Creates a receiver that delivers messages periodically.

The channel is bounded with capacity of 1 and never gets disconnected. Messages will be
sent into the channel in intervals of `duration`. Each message is the instant at which it is
sent.

# Examples

Using a `tick` channel to periodically print elapsed time:

```
use std::time::{Duration, Instant};
use crossbeam_channel::tick;

let start = Instant::now();
let ticker = tick(Duration::from_millis(100));

for _ in 0..5 {
    ticker.recv().unwrap();
    println!("elapsed: {:?}", start.elapsed());
}
```

When messages get sent:

```
use std::thread;
use std::time::{Duration, Instant};
use crossbeam_channel::tick;

// Converts a number of milliseconds into a `Duration`.
let ms = |ms| Duration::from_millis(ms);

// Returns `true` if `a` and `b` are very close `Instant`s.
let eq = |a, b| a + ms(65) > b && b + ms(65) > a;

let start = Instant::now();
let r = tick(ms(100));

// This message was sent 100 ms from the start and received 100 ms from the start.
assert!(eq(r.recv().unwrap(), start + ms(100)));
assert!(eq(Instant::now(), start + ms(100)));

thread::sleep(ms(500));

// This message was sent 200 ms from the start and received 600 ms from the start.
assert!(eq(r.recv().unwrap(), start + ms(200)));
assert!(eq(Instant::now(), start + ms(600)));

// This message was sent 700 ms from the start and received 700 ms from the start.
assert!(eq(r.recv().unwrap(), start + ms(700)));
assert!(eq(Instant::now(), start + ms(700)));
```

```rust
fn tick(duration: std::time::Duration) -> Receiver<std::time::Instant>
```



## crossbeam_channel::channel::unbounded

*Function*

Creates a channel of unbounded capacity.

This channel has a growable buffer that can hold any number of messages at a time.

# Examples

```
use std::thread;
use crossbeam_channel::unbounded;

let (s, r) = unbounded();

// Computes the n-th Fibonacci number.
fn fib(n: i32) -> i32 {
    if n <= 1 {
        n
    } else {
        fib(n - 1) + fib(n - 2)
    }
}

// Spawn an asynchronous computation.
thread::spawn(move || s.send(fib(20)).unwrap());

// Print the result of the computation.
println!("{}", r.recv().unwrap());
```

```rust
fn unbounded<T>() -> (Sender<T>, Receiver<T>)
```



