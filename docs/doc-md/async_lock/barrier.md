**async_lock > barrier**

# Module: barrier

## Contents

**Structs**

- [`Barrier`](#barrier) - A counter to synchronize multiple tasks at the same time.
- [`BarrierWait`](#barrierwait) - The future returned by [`Barrier::wait()`].
- [`BarrierWaitResult`](#barrierwaitresult) - Returned by [`Barrier::wait()`] when all tasks have called it.

---

## async_lock::barrier::Barrier

*Struct*

A counter to synchronize multiple tasks at the same time.

**Methods:**

- `fn new(n: usize) -> Barrier` - Creates a barrier that can block the given number of tasks.
- `fn wait(self: &Self) -> BarrierWait` - Blocks the current task until all tasks reach this point.
- `fn wait_blocking(self: &Self) -> BarrierWaitResult` - Blocks the current thread until all tasks reach this point.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## async_lock::barrier::BarrierWait

*Struct*

The future returned by [`Barrier::wait()`].

**Generic Parameters:**
- 'a

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Future**
  - `fn poll(self: ::core::pin::Pin<& mut Self>, context: & mut ::core::task::Context) -> ::core::task::Poll<<Self as >::Output>`



## async_lock::barrier::BarrierWaitResult

*Struct*

Returned by [`Barrier::wait()`] when all tasks have called it.

# Examples

```
# futures_lite::future::block_on(async {
use async_lock::Barrier;

let barrier = Barrier::new(1);
let barrier_wait_result = barrier.wait().await;
# });
```

**Methods:**

- `fn is_leader(self: &Self) -> bool` - Returns `true` if this task was the last to call to [`Barrier::wait()`].

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



