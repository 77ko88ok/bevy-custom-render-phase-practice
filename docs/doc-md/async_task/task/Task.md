**async_task > task > Task**

# Module: task::Task

## Contents

**Functions**

- [`cancel`](#cancel) - Cancels the task and waits for it to stop running.
- [`detach`](#detach) - Detaches the task to let it keep running in the background.

---

## async_task::task::Task::cancel

*Function*

Cancels the task and waits for it to stop running.

Returns the task's output if it was completed just before it got canceled, or [`None`] if
it didn't complete.

While it's possible to simply drop the [`Task`] to cancel it, this is a cleaner way of
canceling because it also waits for the task to stop running.

# Examples

```
# if cfg!(miri) { return; } // Miri does not support epoll
use smol::{future, Executor, Timer};
use std::thread;
use std::time::Duration;

let ex = Executor::new();

// Spawn a deamon future.
let task = ex.spawn(async {
    loop {
        println!("Even though I'm in an infinite loop, you can still cancel me!");
        Timer::after(Duration::from_secs(1)).await;
    }
});

// Run an executor thread.
thread::spawn(move || future::block_on(ex.run(future::pending::<()>())));

future::block_on(async {
    Timer::after(Duration::from_secs(3)).await;
    task.cancel().await;
});
```

```rust
fn cancel(self: Self) -> Option<T>
```



## async_task::task::Task::detach

*Function*

Detaches the task to let it keep running in the background.

# Examples

```
use smol::{Executor, Timer};
use std::time::Duration;

let ex = Executor::new();

// Spawn a deamon future.
ex.spawn(async {
    loop {
        println!("I'm a daemon task looping forever.");
        Timer::after(Duration::from_secs(1)).await;
    }
})
.detach();
```

```rust
fn detach(self: Self)
```



