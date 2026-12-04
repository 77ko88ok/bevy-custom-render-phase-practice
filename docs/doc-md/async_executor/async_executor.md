**async_executor**

# Module: async_executor

## Contents

**Structs**

- [`Executor`](#executor) - An async executor.
- [`LocalExecutor`](#localexecutor) - A thread-local executor.

---

## async_executor::Executor

*Struct*

An async executor.

# Examples

A multi-threaded executor:

```
use async_channel::unbounded;
use async_executor::Executor;
use easy_parallel::Parallel;
use futures_lite::future;

let ex = Executor::new();
let (signal, shutdown) = unbounded::<()>();

Parallel::new()
    // Run four executor threads.
    .each(0..4, |_| future::block_on(ex.run(shutdown.recv())))
    // Run the main future on the current thread.
    .finish(|| future::block_on(async {
        println!("Hello world!");
        drop(signal);
    }));
```

**Generic Parameters:**
- 'a

**Methods:**

- `fn new() -> Self` - Creates a new executor.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if there are no unfinished tasks.
- `fn spawn<T, impl Future<Output = T> + Send + 'a>(self: &Self, future: impl Trait) -> Task<T>` - Spawns a task onto the executor.
- `fn spawn_many<T, F, impl IntoIterator<Item = F>, impl Extend<Task<F::Output>>>(self: &Self, futures: impl Trait, handles: & mut impl Trait)` - Spawns many tasks onto the executor.
- `fn try_tick(self: &Self) -> bool` - Attempts to run a task if at least one is scheduled.
- `fn tick(self: &Self)` - Runs a single task.
- `fn run<T, impl Future<Output = T>>(self: &Self, future: impl Trait) -> T` - Runs the executor until the given future completes.

**Traits:** Sync, Send

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> Self`



## async_executor::LocalExecutor

*Struct*

A thread-local executor.

The executor can only be run on the thread that created it.

# Examples

```
use async_executor::LocalExecutor;
use futures_lite::future;

let local_ex = LocalExecutor::new();

future::block_on(local_ex.run(async {
    println!("Hello world!");
}));
```

**Generic Parameters:**
- 'a

**Methods:**

- `fn new() -> Self` - Creates a single-threaded executor.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if there are no unfinished tasks.
- `fn spawn<T, impl Future<Output = T> + 'a>(self: &Self, future: impl Trait) -> Task<T>` - Spawns a task onto the executor.
- `fn spawn_many<T, F, impl IntoIterator<Item = F>, impl Extend<Task<F::Output>>>(self: &Self, futures: impl Trait, handles: & mut impl Trait)` - Spawns many tasks onto the executor.
- `fn try_tick(self: &Self) -> bool` - Attempts to run a task if at least one is scheduled.
- `fn tick(self: &Self)` - Runs a single task.
- `fn run<T, impl Future<Output = T>>(self: &Self, future: impl Trait) -> T` - Runs the executor until the given future completes.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



