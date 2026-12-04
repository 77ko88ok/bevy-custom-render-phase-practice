**crossbeam_channel > select**

# Module: select

## Contents

**Structs**

- [`Operation`](#operation) - Identifier associated with an operation by a specific thread on a specific channel.
- [`Select`](#select) - Selects from a set of channel operations.
- [`SelectedOperation`](#selectedoperation) - A selected operation that needs to be completed.
- [`Token`](#token) - Temporary data that gets initialized during select or a blocking operation, and is consumed by

**Enums**

- [`Selected`](#selected) - Current state of a select or a blocking operation.

**Functions**

- [`select`](#select) - Blocks until one of the operations becomes ready and selects it.
- [`select_timeout`](#select_timeout) - Blocks for a limited time until one of the operations becomes ready and selects it.
- [`try_select`](#try_select) - Attempts to select one of the operations without blocking.

**Traits**

- [`SelectHandle`](#selecthandle) - A receiver or a sender that can participate in select.

---

## crossbeam_channel::select::Operation

*Struct*

Identifier associated with an operation by a specific thread on a specific channel.

**Tuple Struct**: `()`



## crossbeam_channel::select::Select

*Struct*

Selects from a set of channel operations.

`Select` allows you to define a set of channel operations, wait until any one of them becomes
ready, and finally execute it. If multiple operations are ready at the same time, a random one
among them is selected.

An operation is considered to be ready if it doesn't have to block. Note that it is ready even
when it will simply return an error because the channel is disconnected.

The [`select!`] macro is a convenience wrapper around `Select`. However, it cannot select over a
dynamically created list of channel operations.

[`select!`]: crate::select!

Once a list of operations has been built with `Select`, there are two different ways of
proceeding:

* Select an operation with [`try_select`], [`select`], or [`select_timeout`]. If successful,
  the returned selected operation has already begun and **must** be completed. If we don't
  complete it, a panic will occur.

* Wait for an operation to become ready with [`try_ready`], [`ready`], or [`ready_timeout`]. If
  successful, we may attempt to execute the operation, but are not obliged to. In fact, it's
  possible for another thread to make the operation not ready just before we try executing it,
  so it's wise to use a retry loop. However, note that these methods might return with success
  spuriously, so it's a good idea to always double check if the operation is really ready.

# Examples

Use [`select`] to receive a message from a list of receivers:

```
use crossbeam_channel::{Receiver, RecvError, Select};

fn recv_multiple<T>(rs: &[Receiver<T>]) -> Result<T, RecvError> {
    // Build a list of operations.
    let mut sel = Select::new();
    for r in rs {
        sel.recv(r);
    }

    // Complete the selected operation.
    let oper = sel.select();
    let index = oper.index();
    oper.recv(&rs[index])
}
```

Use [`ready`] to receive a message from a list of receivers:

```
use crossbeam_channel::{Receiver, RecvError, Select};

fn recv_multiple<T>(rs: &[Receiver<T>]) -> Result<T, RecvError> {
    // Build a list of operations.
    let mut sel = Select::new();
    for r in rs {
        sel.recv(r);
    }

    loop {
        // Wait until a receive operation becomes ready and try executing it.
        let index = sel.ready();
        let res = rs[index].try_recv();

        // If the operation turns out not to be ready, retry.
        if let Err(e) = res {
            if e.is_empty() {
                continue;
            }
        }

        // Success!
        return res.map_err(|_| RecvError);
    }
}
```

[`try_select`]: Select::try_select
[`select`]: Select::select
[`select_timeout`]: Select::select_timeout
[`try_ready`]: Select::try_ready
[`ready`]: Select::ready
[`ready_timeout`]: Select::ready_timeout

**Generic Parameters:**
- 'a

**Methods:**

- `fn new() -> Select<'a>` - Creates an empty list of channel operations for selection.
- `fn new_biased() -> Self` - Creates an empty list of channel operations with biased selection.
- `fn send<T>(self: & mut Self, s: &'a Sender<T>) -> usize` - Adds a send operation.
- `fn recv<T>(self: & mut Self, r: &'a Receiver<T>) -> usize` - Adds a receive operation.
- `fn remove(self: & mut Self, index: usize)` - Removes a previously added operation.
- `fn try_select(self: & mut Self) -> Result<SelectedOperation<'a>, TrySelectError>` - Attempts to select one of the operations without blocking.
- `fn select(self: & mut Self) -> SelectedOperation<'a>` - Blocks until one of the operations becomes ready and selects it.
- `fn select_timeout(self: & mut Self, timeout: Duration) -> Result<SelectedOperation<'a>, SelectTimeoutError>` - Blocks for a limited time until one of the operations becomes ready and selects it.
- `fn select_deadline(self: & mut Self, deadline: Instant) -> Result<SelectedOperation<'a>, SelectTimeoutError>` - Blocks until a given deadline, or until one of the operations becomes ready and selects it.
- `fn try_ready(self: & mut Self) -> Result<usize, TryReadyError>` - Attempts to find a ready operation without blocking.
- `fn ready(self: & mut Self) -> usize` - Blocks until one of the operations becomes ready.
- `fn ready_timeout(self: & mut Self, timeout: Duration) -> Result<usize, ReadyTimeoutError>` - Blocks for a limited time until one of the operations becomes ready.
- `fn ready_deadline(self: & mut Self, deadline: Instant) -> Result<usize, ReadyTimeoutError>` - Blocks until a given deadline, or until one of the operations becomes ready.

**Traits:** Send, Sync

**Trait Implementations:**

- **Default**
  - `fn default() -> Select<'a>`
- **Clone**
  - `fn clone(self: &Self) -> Select<'a>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## crossbeam_channel::select::SelectHandle

*Trait*

A receiver or a sender that can participate in select.

This is a handle that assists select in executing an operation, registration, deciding on the
appropriate deadline for blocking, etc.

**Methods:**

- `try_select`: Attempts to select an operation and returns `true` on success.
- `deadline`: Returns a deadline for an operation, if there is one.
- `register`: Registers an operation for execution and returns `true` if it is now ready.
- `unregister`: Unregisters an operation for execution.
- `accept`: Attempts to select an operation the thread got woken up for and returns `true` on success.
- `is_ready`: Returns `true` if an operation can be executed without blocking.
- `watch`: Registers an operation for readiness notification and returns `true` if it is now ready.
- `unwatch`: Unregisters an operation for readiness notification.



## crossbeam_channel::select::Selected

*Enum*

Current state of a select or a blocking operation.

**Variants:**
- `Waiting` - Still waiting for an operation.
- `Aborted` - The attempt to block the current thread has been aborted.
- `Disconnected` - An operation became ready because a channel is disconnected.
- `Operation(Operation)` - An operation became ready because a message can be sent or received.



## crossbeam_channel::select::SelectedOperation

*Struct*

A selected operation that needs to be completed.

To complete the operation, call [`send`] or [`recv`].

# Panics

Forgetting to complete the operation is an error and might lead to deadlocks. If a
`SelectedOperation` is dropped without completion, a panic occurs.

[`send`]: SelectedOperation::send
[`recv`]: SelectedOperation::recv

**Generic Parameters:**
- 'a

**Methods:**

- `fn index(self: &Self) -> usize` - Returns the index of the selected operation.
- `fn send<T>(self: Self, s: &Sender<T>, msg: T) -> Result<(), SendError<T>>` - Completes the send operation.
- `fn recv<T>(self: Self, r: &Receiver<T>) -> Result<T, RecvError>` - Completes the receive operation.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## crossbeam_channel::select::Token

*Struct*

Temporary data that gets initialized during select or a blocking operation, and is consumed by
`read` or `write`.

Each field contains data associated with a specific channel flavor.



## crossbeam_channel::select::select

*Function*

Blocks until one of the operations becomes ready and selects it.

```rust
fn select<'a>(handles: & mut [(&'a dyn SelectHandle, usize, *const u8)], is_biased: bool) -> SelectedOperation<'a>
```



## crossbeam_channel::select::select_timeout

*Function*

Blocks for a limited time until one of the operations becomes ready and selects it.

```rust
fn select_timeout<'a>(handles: & mut [(&'a dyn SelectHandle, usize, *const u8)], timeout: std::time::Duration, is_biased: bool) -> Result<SelectedOperation<'a>, crate::err::SelectTimeoutError>
```



## crossbeam_channel::select::try_select

*Function*

Attempts to select one of the operations without blocking.

```rust
fn try_select<'a>(handles: & mut [(&'a dyn SelectHandle, usize, *const u8)], is_biased: bool) -> Result<SelectedOperation<'a>, crate::err::TrySelectError>
```



