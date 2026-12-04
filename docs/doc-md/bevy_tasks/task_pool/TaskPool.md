**bevy_tasks > task_pool > TaskPool**

# Module: task_pool::TaskPool

## Contents

**Functions**

- [`scope`](#scope) - Allows spawning non-`'static` futures on the thread pool. The function takes a callback,
- [`spawn`](#spawn) - Spawns a static future onto the thread pool. The returned [`Task`] is a
- [`spawn_local`](#spawn_local) - Spawns a static future on the thread-local async executor for the

---

## bevy_tasks::task_pool::TaskPool::scope

*Function*

Allows spawning non-`'static` futures on the thread pool. The function takes a callback,
passing a scope object into it. The scope object provided to the callback can be used
to spawn tasks. This function will await the completion of all tasks before returning.

This is similar to [`thread::scope`] and `rayon::scope`.

# Example

```
use bevy_tasks::TaskPool;

let pool = TaskPool::new();
let mut x = 0;
let results = pool.scope(|s| {
    s.spawn(async {
        // you can borrow the spawner inside a task and spawn tasks from within the task
        s.spawn(async {
            // borrow x and mutate it.
            x = 2;
            // return a value from the task
            1
        });
        // return some other value from the first task
        0
    });
});

// The ordering of results is non-deterministic if you spawn from within tasks as above.
// If you're doing this, you'll have to write your code to not depend on the ordering.
assert!(results.contains(&0));
assert!(results.contains(&1));

// The ordering is deterministic if you only spawn directly from the closure function.
let results = pool.scope(|s| {
    s.spawn(async { 0 });
    s.spawn(async { 1 });
});
assert_eq!(&results[..], &[0, 1]);

// You can access x after scope runs, since it was only temporarily borrowed in the scope.
assert_eq!(x, 2);
```

# Lifetimes

The [`Scope`] object takes two lifetimes: `'scope` and `'env`.

The `'scope` lifetime represents the lifetime of the scope. That is the time during
which the provided closure and tasks that are spawned into the scope are run.

The `'env` lifetime represents the lifetime of whatever is borrowed by the scope.
Thus this lifetime must outlive `'scope`.

```compile_fail
use bevy_tasks::TaskPool;
fn scope_escapes_closure() {
    let pool = TaskPool::new();
    let foo = Box::new(42);
    pool.scope(|scope| {
        std::thread::spawn(move || {
            // UB. This could spawn on the scope after `.scope` returns and the internal Scope is dropped.
            scope.spawn(async move {
                assert_eq!(*foo, 42);
            });
        });
    });
}
```

```compile_fail
use bevy_tasks::TaskPool;
fn cannot_borrow_from_closure() {
    let pool = TaskPool::new();
    pool.scope(|scope| {
        let x = 1;
        let y = &x;
        scope.spawn(async move {
            assert_eq!(*y, 1);
        });
    });
}

```rust
fn scope<'env, F, T>(self: &Self, f: F) -> Vec<T>
```



## bevy_tasks::task_pool::TaskPool::spawn

*Function*

Spawns a static future onto the thread pool. The returned [`Task`] is a
future that can be polled for the result. It can also be canceled and
"detached", allowing the task to continue running even if dropped. In
any case, the pool will execute the task even without polling by the
end-user.

If the provided future is non-`Send`, [`TaskPool::spawn_local`] should
be used instead.

```rust
fn spawn<T, impl Future<Output = T> + Send + 'static>(self: &Self, future: impl Trait) -> Task<T>
```



## bevy_tasks::task_pool::TaskPool::spawn_local

*Function*

Spawns a static future on the thread-local async executor for the
current thread. The task will run entirely on the thread the task was
spawned on.

The returned [`Task`] is a future that can be polled for the
result. It can also be canceled and "detached", allowing the task to
continue running even if dropped. In any case, the pool will execute the
task even without polling by the end-user.

Users should generally prefer to use [`TaskPool::spawn`] instead,
unless the provided future is not `Send`.

```rust
fn spawn_local<T, impl Future<Output = T> + 'static>(self: &Self, future: impl Trait) -> Task<T>
```



