**async_task > runnable > Runnable**

# Module: runnable::Runnable

## Contents

**Functions**

- [`run`](#run) - Runs the task by polling its future.

---

## async_task::runnable::Runnable::run

*Function*

Runs the task by polling its future.

Returns `true` if the task was woken while running, in which case the [`Runnable`] gets
rescheduled at the end of this method invocation. Otherwise, returns `false` and the
[`Runnable`] vanishes until the task is woken.
The return value is just a hint: `true` usually indicates that the task has yielded, i.e.
it woke itself and then gave the control back to the executor.

If the [`Task`] handle was dropped or if [`cancel()`][`Task::cancel()`] was called, then
this method simply destroys the task.

If the polled future panics, this method propagates the panic, and awaiting the [`Task`]
after that will also result in a panic.

# Examples

```
// A function that schedules the task when it gets woken up.
let (s, r) = flume::unbounded();
let schedule = move |runnable| s.send(runnable).unwrap();

// Create a task with a simple future and the schedule function.
let (runnable, task) = async_task::spawn(async { 1 + 2 }, schedule);

// Run the task and check its output.
runnable.run();
assert_eq!(smol::future::block_on(task), 3);
```

```rust
fn run(self: Self) -> bool
```



