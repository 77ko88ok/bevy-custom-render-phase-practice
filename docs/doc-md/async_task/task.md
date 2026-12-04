**async_task > task**

# Module: task

## Contents

**Structs**

- [`FallibleTask`](#fallibletask) - A spawned task with a fallible response.
- [`Task`](#task) - A spawned task.

---

## async_task::task::FallibleTask

*Struct*

A spawned task with a fallible response.

This type behaves like [`Task`], however it produces an `Option<T>` when
polled and will return `None` if the executor dropped its
[`Runnable`][`super::Runnable`] without being run.

This can be useful to avoid the panic produced when polling the `Task`
future if the executor dropped its `Runnable`.

**Generic Parameters:**
- T
- M

**Methods:**

- `fn detach(self: Self)` - Detaches the task to let it keep running in the background.
- `fn cancel(self: Self) -> Option<T>` - Cancels the task and waits for it to stop running.
- `fn is_finished(self: &Self) -> bool` - Returns `true` if the current task is finished.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`



## async_task::task::Task

*Struct*

A spawned task.

A [`Task`] can be awaited to retrieve the output of its future.

Dropping a [`Task`] cancels it, which means its future won't be polled again. To drop the
[`Task`] handle without canceling it, use [`detach()`][`Task::detach()`] instead. To cancel a
task gracefully and wait until it is fully destroyed, use the [`cancel()`][Task::cancel()]
method.

Note that canceling a task actually wakes it and reschedules one last time. Then, the executor
can destroy the task by simply dropping its [`Runnable`][`super::Runnable`] or by invoking
[`run()`][`super::Runnable::run()`].

# Examples

```
use smol::{future, Executor};
use std::thread;

let ex = Executor::new();

// Spawn a future onto the executor.
let task = ex.spawn(async {
    println!("Hello from a task!");
    1 + 2
});

// Run an executor thread.
thread::spawn(move || future::block_on(ex.run(future::pending::<()>())));

// Wait for the task's output.
assert_eq!(future::block_on(task), 3);
```

**Generic Parameters:**
- T
- M

**Methods:**

- `fn detach(self: Self)` - Detaches the task to let it keep running in the background.
- `fn cancel(self: Self) -> Option<T>` - Cancels the task and waits for it to stop running.
- `fn fallible(self: Self) -> FallibleTask<T, M>` - Converts this task into a [`FallibleTask`].
- `fn is_finished(self: &Self) -> bool` - Returns `true` if the current task is finished.
- `fn metadata(self: &Self) -> &M` - Get the metadata associated with this task.

**Traits:** Sync, Send

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`
- **Drop**
  - `fn drop(self: & mut Self)`



