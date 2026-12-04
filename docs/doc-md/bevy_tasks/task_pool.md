**bevy_tasks > task_pool**

# Module: task_pool

## Contents

**Structs**

- [`Scope`](#scope) - A [`TaskPool`] scope for running one or more non-`'static` futures.
- [`TaskPool`](#taskpool) - A thread pool for executing tasks.
- [`TaskPoolBuilder`](#taskpoolbuilder) - Used to create a [`TaskPool`]

---

## bevy_tasks::task_pool::Scope

*Struct*

A [`TaskPool`] scope for running one or more non-`'static` futures.

For more information, see [`TaskPool::scope`].

**Generic Parameters:**
- 'scope
- 'env
- T

**Methods:**

- `fn spawn<Fut>(self: &Self, f: Fut)` - Spawns a scoped future onto the thread pool. The scope *must* outlive
- `fn spawn_on_scope<Fut>(self: &Self, f: Fut)` - Spawns a scoped future onto the thread the scope is run on. The scope *must* outlive
- `fn spawn_on_external<Fut>(self: &Self, f: Fut)` - Spawns a scoped future onto the thread of the external thread executor.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_tasks::task_pool::TaskPool

*Struct*

A thread pool for executing tasks.

While futures usually need to be polled to be executed, Bevy tasks are being
automatically driven by the pool on threads owned by the pool. The [`Task`]
future only needs to be polled in order to receive the result. (For that
purpose, it is often stored in a component or resource, see the
`async_compute` example.)

If the result is not required, one may also use [`Task::detach`] and the pool
will still execute a task, even if it is dropped.

**Methods:**

- `fn get_thread_executor() -> Arc<ThreadExecutor<'static>>` - Each thread should only create one `ThreadExecutor`, otherwise, there are good chances they will deadlock
- `fn new() -> Self` - Create a `TaskPool` with the default configuration.
- `fn thread_num(self: &Self) -> usize` - Return the number of threads owned by the task pool
- `fn scope<'env, F, T>(self: &Self, f: F) -> Vec<T>` - Allows spawning non-`'static` futures on the thread pool. The function takes a callback,
- `fn scope_with_executor<'env, F, T>(self: &Self, tick_task_pool_executor: bool, external_executor: Option<&ThreadExecutor>, f: F) -> Vec<T>` - This allows passing an external executor to spawn tasks on. When you pass an external executor
- `fn spawn<T, impl Future<Output = T> + Send + 'static>(self: &Self, future: impl Trait) -> Task<T>` - Spawns a static future onto the thread pool. The returned [`Task`] is a
- `fn spawn_local<T, impl Future<Output = T> + 'static>(self: &Self, future: impl Trait) -> Task<T>` - Spawns a static future on the thread-local async executor for the
- `fn with_local_executor<F, R>(self: &Self, f: F) -> R` - Runs a function with the local executor. Typically used to tick

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Drop**
  - `fn drop(self: & mut Self)`



## bevy_tasks::task_pool::TaskPoolBuilder

*Struct*

Used to create a [`TaskPool`]

**Methods:**

- `fn new() -> Self` - Creates a new [`TaskPoolBuilder`] instance
- `fn num_threads(self: Self, num_threads: usize) -> Self` - Override the number of threads created for the pool. If unset, we default to the number
- `fn stack_size(self: Self, stack_size: usize) -> Self` - Override the stack size of the threads created for the pool
- `fn thread_name(self: Self, thread_name: String) -> Self` - Override the name of the threads created for the pool. If set, threads will
- `fn on_thread_spawn<impl Fn() + Send + Sync + 'static>(self: Self, f: impl Trait) -> Self` - Sets a callback that is invoked once for every created thread as it starts.
- `fn on_thread_destroy<impl Fn() + Send + Sync + 'static>(self: Self, f: impl Trait) -> Self` - Sets a callback that is invoked once for every created thread as it terminates.
- `fn build(self: Self) -> TaskPool` - Creates a new [`TaskPool`] based on the current options.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



