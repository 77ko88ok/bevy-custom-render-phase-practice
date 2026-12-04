**crossbeam_channel > select > Select**

# Module: select::Select

## Contents

**Functions**

- [`ready`](#ready) - Blocks until one of the operations becomes ready.
- [`ready_timeout`](#ready_timeout) - Blocks for a limited time until one of the operations becomes ready.
- [`recv`](#recv) - Adds a receive operation.
- [`select`](#select) - Blocks until one of the operations becomes ready and selects it.
- [`select_timeout`](#select_timeout) - Blocks for a limited time until one of the operations becomes ready and selects it.
- [`send`](#send) - Adds a send operation.
- [`try_ready`](#try_ready) - Attempts to find a ready operation without blocking.
- [`try_select`](#try_select) - Attempts to select one of the operations without blocking.

---

## crossbeam_channel::select::Select::ready

*Function*

Blocks until one of the operations becomes ready.

Once an operation becomes ready, its index is returned. If multiple operations are ready at
the same time, a random one among them is chosen.

An operation is considered to be ready if it doesn't have to block. Note that it is ready
even when it will simply return an error because the channel is disconnected.

Note that this method might return with success spuriously, so it's a good idea to always
double check if the operation is really ready.

# Panics

Panics if no operations have been added to `Select`.

# Examples

```
use std::thread;
use std::time::Duration;
use crossbeam_channel::{unbounded, Select};

let (s1, r1) = unbounded();
let (s2, r2) = unbounded();

thread::spawn(move || {
    thread::sleep(Duration::from_secs(1));
    s1.send(10).unwrap();
});
thread::spawn(move || s2.send(20).unwrap());

let mut sel = Select::new();
let oper1 = sel.recv(&r1);
let oper2 = sel.recv(&r2);

// The second operation will be selected because it becomes ready first.
match sel.ready() {
    i if i == oper1 => assert_eq!(r1.try_recv(), Ok(10)),
    i if i == oper2 => assert_eq!(r2.try_recv(), Ok(20)),
    _ => unreachable!(),
}
```

```rust
fn ready(self: & mut Self) -> usize
```



## crossbeam_channel::select::Select::ready_timeout

*Function*

Blocks for a limited time until one of the operations becomes ready.

If an operation becomes ready, its index is returned. If multiple operations are ready at
the same time, a random one among them is chosen. If none of the operations become ready
for the specified duration, an error is returned.

An operation is considered to be ready if it doesn't have to block. Note that it is ready
even when it will simply return an error because the channel is disconnected.

Note that this method might return with success spuriously, so it's a good idea to double
check if the operation is really ready.

# Examples

```
use std::thread;
use std::time::Duration;
use crossbeam_channel::{unbounded, Select};

let (s1, r1) = unbounded();
let (s2, r2) = unbounded();

thread::spawn(move || {
    thread::sleep(Duration::from_secs(1));
    s1.send(10).unwrap();
});
thread::spawn(move || s2.send(20).unwrap());

let mut sel = Select::new();
let oper1 = sel.recv(&r1);
let oper2 = sel.recv(&r2);

// The second operation will be selected because it becomes ready first.
match sel.ready_timeout(Duration::from_millis(500)) {
    Err(_) => panic!("should not have timed out"),
    Ok(i) if i == oper1 => assert_eq!(r1.try_recv(), Ok(10)),
    Ok(i) if i == oper2 => assert_eq!(r2.try_recv(), Ok(20)),
    Ok(_) => unreachable!(),
}
```

```rust
fn ready_timeout(self: & mut Self, timeout: Duration) -> Result<usize, ReadyTimeoutError>
```



## crossbeam_channel::select::Select::recv

*Function*

Adds a receive operation.

Returns the index of the added operation.

# Examples

```
use crossbeam_channel::{unbounded, Select};

let (s, r) = unbounded::<i32>();

let mut sel = Select::new();
let index = sel.recv(&r);
```

```rust
fn recv<T>(self: & mut Self, r: &'a Receiver<T>) -> usize
```



## crossbeam_channel::select::Select::select

*Function*

Blocks until one of the operations becomes ready and selects it.

Once an operation becomes ready, it is selected and returned. If multiple operations are
ready at the same time, a random one among them is selected.

An operation is considered to be ready if it doesn't have to block. Note that it is ready
even when it will simply return an error because the channel is disconnected.

The selected operation must be completed with [`SelectedOperation::send`]
or [`SelectedOperation::recv`].

# Panics

Panics if no operations have been added to `Select`.

# Examples

```
use std::thread;
use std::time::Duration;
use crossbeam_channel::{unbounded, Select};

let (s1, r1) = unbounded();
let (s2, r2) = unbounded();

thread::spawn(move || {
    thread::sleep(Duration::from_secs(1));
    s1.send(10).unwrap();
});
thread::spawn(move || s2.send(20).unwrap());

let mut sel = Select::new();
let oper1 = sel.recv(&r1);
let oper2 = sel.recv(&r2);

// The second operation will be selected because it becomes ready first.
let oper = sel.select();
match oper.index() {
    i if i == oper1 => assert_eq!(oper.recv(&r1), Ok(10)),
    i if i == oper2 => assert_eq!(oper.recv(&r2), Ok(20)),
    _ => unreachable!(),
}
```

```rust
fn select(self: & mut Self) -> SelectedOperation<'a>
```



## crossbeam_channel::select::Select::select_timeout

*Function*

Blocks for a limited time until one of the operations becomes ready and selects it.

If an operation becomes ready, it is selected and returned. If multiple operations are
ready at the same time, a random one among them is selected. If none of the operations
become ready for the specified duration, an error is returned.

An operation is considered to be ready if it doesn't have to block. Note that it is ready
even when it will simply return an error because the channel is disconnected.

The selected operation must be completed with [`SelectedOperation::send`]
or [`SelectedOperation::recv`].

# Examples

```
use std::thread;
use std::time::Duration;
use crossbeam_channel::{unbounded, Select};

let (s1, r1) = unbounded();
let (s2, r2) = unbounded();

thread::spawn(move || {
    thread::sleep(Duration::from_secs(1));
    s1.send(10).unwrap();
});
thread::spawn(move || s2.send(20).unwrap());

let mut sel = Select::new();
let oper1 = sel.recv(&r1);
let oper2 = sel.recv(&r2);

// The second operation will be selected because it becomes ready first.
let oper = sel.select_timeout(Duration::from_millis(500));
match oper {
    Err(_) => panic!("should not have timed out"),
    Ok(oper) => match oper.index() {
        i if i == oper1 => assert_eq!(oper.recv(&r1), Ok(10)),
        i if i == oper2 => assert_eq!(oper.recv(&r2), Ok(20)),
        _ => unreachable!(),
    }
}
```

```rust
fn select_timeout(self: & mut Self, timeout: Duration) -> Result<SelectedOperation<'a>, SelectTimeoutError>
```



## crossbeam_channel::select::Select::send

*Function*

Adds a send operation.

Returns the index of the added operation.

# Examples

```
use crossbeam_channel::{unbounded, Select};

let (s, r) = unbounded::<i32>();

let mut sel = Select::new();
let index = sel.send(&s);
```

```rust
fn send<T>(self: & mut Self, s: &'a Sender<T>) -> usize
```



## crossbeam_channel::select::Select::try_ready

*Function*

Attempts to find a ready operation without blocking.

If an operation is ready, its index is returned. If multiple operations are ready at the
same time, a random one among them is chosen. If none of the operations are ready, an error
is returned.

An operation is considered to be ready if it doesn't have to block. Note that it is ready
even when it will simply return an error because the channel is disconnected.

Note that this method might return with success spuriously, so it's a good idea to always
double check if the operation is really ready.

# Examples

```
use crossbeam_channel::{unbounded, Select};

let (s1, r1) = unbounded();
let (s2, r2) = unbounded();

s1.send(10).unwrap();
s2.send(20).unwrap();

let mut sel = Select::new();
let oper1 = sel.recv(&r1);
let oper2 = sel.recv(&r2);

// Both operations are initially ready, so a random one will be chosen.
match sel.try_ready() {
    Err(_) => panic!("both operations should be ready"),
    Ok(i) if i == oper1 => assert_eq!(r1.try_recv(), Ok(10)),
    Ok(i) if i == oper2 => assert_eq!(r2.try_recv(), Ok(20)),
    Ok(_) => unreachable!(),
}
```

```rust
fn try_ready(self: & mut Self) -> Result<usize, TryReadyError>
```



## crossbeam_channel::select::Select::try_select

*Function*

Attempts to select one of the operations without blocking.

If an operation is ready, it is selected and returned. If multiple operations are ready at
the same time, a random one among them is selected. If none of the operations are ready, an
error is returned.

An operation is considered to be ready if it doesn't have to block. Note that it is ready
even when it will simply return an error because the channel is disconnected.

The selected operation must be completed with [`SelectedOperation::send`]
or [`SelectedOperation::recv`].

# Examples

```
use crossbeam_channel::{unbounded, Select};

let (s1, r1) = unbounded();
let (s2, r2) = unbounded();

s1.send(10).unwrap();
s2.send(20).unwrap();

let mut sel = Select::new();
let oper1 = sel.recv(&r1);
let oper2 = sel.recv(&r2);

// Both operations are initially ready, so a random one will be executed.
let oper = sel.try_select();
match oper {
    Err(_) => panic!("both operations should be ready"),
    Ok(oper) => match oper.index() {
        i if i == oper1 => assert_eq!(oper.recv(&r1), Ok(10)),
        i if i == oper2 => assert_eq!(oper.recv(&r2), Ok(20)),
        _ => unreachable!(),
    }
}
```

```rust
fn try_select(self: & mut Self) -> Result<SelectedOperation<'a>, TrySelectError>
```



