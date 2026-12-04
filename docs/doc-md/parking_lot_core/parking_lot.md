**parking_lot_core > parking_lot**

# Module: parking_lot

## Contents

**Modules**

- [`deadlock`](#deadlock) - \[Experimental\] Deadlock detection

**Structs**

- [`ParkToken`](#parktoken) - A value associated with a parked thread which can be used by `unpark_filter`.
- [`UnparkResult`](#unparkresult) - Result of an unpark operation.
- [`UnparkToken`](#unparktoken) - A value which is passed from an unparker to a parked thread.

**Enums**

- [`FilterOp`](#filterop) - Operation that `unpark_filter` should perform for each thread.
- [`ParkResult`](#parkresult) - Result of a park operation.
- [`RequeueOp`](#requeueop) - Operation that `unpark_requeue` should perform.

**Functions**

- [`park`](#park) - Parks the current thread in the queue associated with the given key.
- [`unpark_all`](#unpark_all) - Unparks all threads in the queue associated with the given key.
- [`unpark_filter`](#unpark_filter) - Unparks a number of threads from the front of the queue associated with
- [`unpark_one`](#unpark_one) - Unparks one thread from the queue associated with the given key.
- [`unpark_requeue`](#unpark_requeue) - Removes all threads from the queue associated with `key_from`, optionally

**Constants**

- [`DEFAULT_PARK_TOKEN`](#default_park_token) - A default park token to use.
- [`DEFAULT_UNPARK_TOKEN`](#default_unpark_token) - A default unpark token to use.

---

## parking_lot_core::parking_lot::DEFAULT_PARK_TOKEN

*Constant*: `ParkToken`

A default park token to use.



## parking_lot_core::parking_lot::DEFAULT_UNPARK_TOKEN

*Constant*: `UnparkToken`

A default unpark token to use.



## parking_lot_core::parking_lot::FilterOp

*Enum*

Operation that `unpark_filter` should perform for each thread.

**Variants:**
- `Unpark` - Unpark the thread and continue scanning the list of parked threads.
- `Skip` - Don't unpark the thread and continue scanning the list of parked threads.
- `Stop` - Don't unpark the thread and stop scanning the list of parked threads.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## parking_lot_core::parking_lot::ParkResult

*Enum*

Result of a park operation.

**Variants:**
- `Unparked(UnparkToken)` - We were unparked by another thread with the given token.
- `Invalid` - The validation callback returned false.
- `TimedOut` - The timeout expired.

**Methods:**

- `fn is_unparked(self: Self) -> bool` - Returns true if we were unparked by another thread.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## parking_lot_core::parking_lot::ParkToken

*Struct*

A value associated with a parked thread which can be used by `unpark_filter`.

**Tuple Struct**: `(usize)`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## parking_lot_core::parking_lot::RequeueOp

*Enum*

Operation that `unpark_requeue` should perform.

**Variants:**
- `Abort` - Abort the operation without doing anything.
- `UnparkOneRequeueRest` - Unpark one thread and requeue the rest onto the target queue.
- `RequeueAll` - Requeue all threads onto the target queue.
- `UnparkOne` - Unpark one thread and leave the rest parked. No requeuing is done.
- `RequeueOne` - Requeue one thread and leave the rest parked on the original queue.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## parking_lot_core::parking_lot::UnparkResult

*Struct*

Result of an unpark operation.

**Fields:**
- `unparked_threads: usize` - The number of threads that were unparked.
- `requeued_threads: usize` - The number of threads that were requeued.
- `have_more_threads: bool` - Whether there are any threads remaining in the queue. This only returns
- `be_fair: bool` - This is set to true on average once every 0.5ms for any given key. It

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## parking_lot_core::parking_lot::UnparkToken

*Struct*

A value which is passed from an unparker to a parked thread.

**Tuple Struct**: `(usize)`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## Module: deadlock

\[Experimental\] Deadlock detection

Enabled via the `deadlock_detection` feature flag.



## parking_lot_core::parking_lot::park

*Function*

Parks the current thread in the queue associated with the given key.

The `validate` function is called while the queue is locked and can abort
the operation by returning false. If `validate` returns true then the
current thread is appended to the queue and the queue is unlocked.

The `before_sleep` function is called after the queue is unlocked but before
the thread is put to sleep. The thread will then sleep until it is unparked
or the given timeout is reached.

The `timed_out` function is also called while the queue is locked, but only
if the timeout was reached. It is passed the key of the queue it was in when
it timed out, which may be different from the original key if
`unpark_requeue` was called. It is also passed a bool which indicates
whether it was the last thread in the queue.

# Safety

You should only call this function with an address that you control, since
you could otherwise interfere with the operation of other synchronization
primitives.

The `validate` and `timed_out` functions are called while the queue is
locked and must not panic or call into any function in `parking_lot`.

The `before_sleep` function is called outside the queue lock and is allowed
to call `unpark_one`, `unpark_all`, `unpark_requeue` or `unpark_filter`, but
it is not allowed to call `park` or panic.

```rust
fn park<impl FnOnce() -> bool, impl FnOnce(), impl FnOnce(usize, bool)>(key: usize, validate: impl Trait, before_sleep: impl Trait, timed_out: impl Trait, park_token: ParkToken, timeout: Option<std::time::Instant>) -> ParkResult
```



## parking_lot_core::parking_lot::unpark_all

*Function*

Unparks all threads in the queue associated with the given key.

The given `UnparkToken` is passed to all unparked threads.

This function returns the number of threads that were unparked.

# Safety

You should only call this function with an address that you control, since
you could otherwise interfere with the operation of other synchronization
primitives.

The `parking_lot` functions are not re-entrant and calling this method
from the context of an asynchronous signal handler may result in undefined
behavior, including corruption of internal state and/or deadlocks.

```rust
fn unpark_all(key: usize, unpark_token: UnparkToken) -> usize
```



## parking_lot_core::parking_lot::unpark_filter

*Function*

Unparks a number of threads from the front of the queue associated with
`key` depending on the results of a filter function which inspects the
`ParkToken` associated with each thread.

The `filter` function is called for each thread in the queue or until
`FilterOp::Stop` is returned. This function is passed the `ParkToken`
associated with a particular thread, which is unparked if `FilterOp::Unpark`
is returned.

The `callback` function is also called while both queues are locked. It is
passed an `UnparkResult` indicating the number of threads that were unparked
and whether there are still parked threads in the queue. This `UnparkResult`
value is also returned by `unpark_filter`.

The `callback` function should return an `UnparkToken` value which will be
passed to all threads that are unparked. If no thread is unparked then the
returned value is ignored.

# Safety

You should only call this function with an address that you control, since
you could otherwise interfere with the operation of other synchronization
primitives.

The `filter` and `callback` functions are called while the queue is locked
and must not panic or call into any function in `parking_lot`.

```rust
fn unpark_filter<impl FnMut(ParkToken) -> FilterOp, impl FnOnce(UnparkResult) -> UnparkToken>(key: usize, filter: impl Trait, callback: impl Trait) -> UnparkResult
```



## parking_lot_core::parking_lot::unpark_one

*Function*

Unparks one thread from the queue associated with the given key.

The `callback` function is called while the queue is locked and before the
target thread is woken up. The `UnparkResult` argument to the function
indicates whether a thread was found in the queue and whether this was the
last thread in the queue. This value is also returned by `unpark_one`.

The `callback` function should return an `UnparkToken` value which will be
passed to the thread that is unparked. If no thread is unparked then the
returned value is ignored.

# Safety

You should only call this function with an address that you control, since
you could otherwise interfere with the operation of other synchronization
primitives.

The `callback` function is called while the queue is locked and must not
panic or call into any function in `parking_lot`.

The `parking_lot` functions are not re-entrant and calling this method
from the context of an asynchronous signal handler may result in undefined
behavior, including corruption of internal state and/or deadlocks.

```rust
fn unpark_one<impl FnOnce(UnparkResult) -> UnparkToken>(key: usize, callback: impl Trait) -> UnparkResult
```



## parking_lot_core::parking_lot::unpark_requeue

*Function*

Removes all threads from the queue associated with `key_from`, optionally
unparks the first one and requeues the rest onto the queue associated with
`key_to`.

The `validate` function is called while both queues are locked. Its return
value will determine which operation is performed, or whether the operation
should be aborted. See `RequeueOp` for details about the different possible
return values.

The `callback` function is also called while both queues are locked. It is
passed the `RequeueOp` returned by `validate` and an `UnparkResult`
indicating whether a thread was unparked and whether there are threads still
parked in the new queue. This `UnparkResult` value is also returned by
`unpark_requeue`.

The `callback` function should return an `UnparkToken` value which will be
passed to the thread that is unparked. If no thread is unparked then the
returned value is ignored.

# Safety

You should only call this function with an address that you control, since
you could otherwise interfere with the operation of other synchronization
primitives.

The `validate` and `callback` functions are called while the queue is locked
and must not panic or call into any function in `parking_lot`.

```rust
fn unpark_requeue<impl FnOnce() -> RequeueOp, impl FnOnce(RequeueOp, UnparkResult) -> UnparkToken>(key_from: usize, key_to: usize, validate: impl Trait, callback: impl Trait) -> UnparkResult
```



