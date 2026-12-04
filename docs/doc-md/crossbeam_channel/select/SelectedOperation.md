**crossbeam_channel > select > SelectedOperation**

# Module: select::SelectedOperation

## Contents

**Functions**

- [`recv`](#recv) - Completes the receive operation.
- [`send`](#send) - Completes the send operation.

---

## crossbeam_channel::select::SelectedOperation::recv

*Function*

Completes the receive operation.

The passed [`Receiver`] reference must be the same one that was used in [`Select::recv`]
when the operation was added.

# Panics

Panics if an incorrect [`Receiver`] reference is passed.

# Examples

```
use crossbeam_channel::{bounded, Select, RecvError};

let (s, r) = bounded::<i32>(0);
drop(s);

let mut sel = Select::new();
let oper1 = sel.recv(&r);

let oper = sel.select();
assert_eq!(oper.index(), oper1);
assert_eq!(oper.recv(&r), Err(RecvError));
```

```rust
fn recv<T>(self: Self, r: &Receiver<T>) -> Result<T, RecvError>
```



## crossbeam_channel::select::SelectedOperation::send

*Function*

Completes the send operation.

The passed [`Sender`] reference must be the same one that was used in [`Select::send`]
when the operation was added.

# Panics

Panics if an incorrect [`Sender`] reference is passed.

# Examples

```
use crossbeam_channel::{bounded, Select, SendError};

let (s, r) = bounded::<i32>(0);
drop(r);

let mut sel = Select::new();
let oper1 = sel.send(&s);

let oper = sel.select();
assert_eq!(oper.index(), oper1);
assert_eq!(oper.send(&s, 10), Err(SendError(10)));
```

```rust
fn send<T>(self: Self, s: &Sender<T>, msg: T) -> Result<(), SendError<T>>
```



