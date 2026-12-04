**bevy_tasks > thread_executor**

# Module: thread_executor

## Contents

**Structs**

- [`ThreadExecutor`](#threadexecutor) - An executor that can only be ticked on the thread it was instantiated on. But
- [`ThreadExecutorTicker`](#threadexecutorticker) - Used to tick the [`ThreadExecutor`]. The executor does not

---

## bevy_tasks::thread_executor::ThreadExecutor

*Struct*

An executor that can only be ticked on the thread it was instantiated on. But
can spawn `Send` tasks from other threads.

# Example
```
# use std::sync::{Arc, atomic::{AtomicI32, Ordering}};
use bevy_tasks::ThreadExecutor;

let thread_executor = ThreadExecutor::new();
let count = Arc::new(AtomicI32::new(0));

// create some owned values that can be moved into another thread
let count_clone = count.clone();

std::thread::scope(|scope| {
    scope.spawn(|| {
        // we cannot get the ticker from another thread
        let not_thread_ticker = thread_executor.ticker();
        assert!(not_thread_ticker.is_none());

        // but we can spawn tasks from another thread
        thread_executor.spawn(async move {
            count_clone.fetch_add(1, Ordering::Relaxed);
        }).detach();
    });
});

// the tasks do not make progress unless the executor is manually ticked
assert_eq!(count.load(Ordering::Relaxed), 0);

// tick the ticker until task finishes
let thread_ticker = thread_executor.ticker().unwrap();
thread_ticker.try_tick();
assert_eq!(count.load(Ordering::Relaxed), 1);
```

**Generic Parameters:**
- 'task

**Methods:**

- `fn new() -> Self` - create a new [`ThreadExecutor`]
- `fn spawn<T, impl Future<Output = T> + Send + 'task>(self: &Self, future: impl Trait) -> Task<T>` - Spawn a task on the thread executor
- `fn ticker<'ticker>(self: &'ticker Self) -> Option<ThreadExecutorTicker<'task, 'ticker>>` - Gets the [`ThreadExecutorTicker`] for this executor.
- `fn is_same(self: &Self, other: &Self) -> bool` - Returns true if `self` and `other`'s executor is same

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_tasks::thread_executor::ThreadExecutorTicker

*Struct*

Used to tick the [`ThreadExecutor`]. The executor does not
make progress unless it is manually ticked on the thread it was
created on.

**Generic Parameters:**
- 'task
- 'ticker

**Methods:**

- `fn tick(self: &Self)` - Tick the thread executor.
- `fn try_tick(self: &Self) -> bool` - Synchronously try to tick a task on the executor.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



