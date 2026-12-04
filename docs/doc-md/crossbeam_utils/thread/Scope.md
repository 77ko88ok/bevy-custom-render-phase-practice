**crossbeam_utils > thread > Scope**

# Module: thread::Scope

## Contents

**Functions**

- [`spawn`](#spawn) - Spawns a scoped thread.

---

## crossbeam_utils::thread::Scope::spawn

*Function*

Spawns a scoped thread.

This method is similar to the [`spawn`] function in Rust's standard library. The difference
is that this thread is scoped, meaning it's guaranteed to terminate before the scope exits,
allowing it to reference variables outside the scope.

The scoped thread is passed a reference to this scope as an argument, which can be used for
spawning nested threads.

The returned [handle](ScopedJoinHandle) can be used to manually
[join](ScopedJoinHandle::join) the thread before the scope exits.

This will create a thread using default parameters of [`ScopedThreadBuilder`], if you want to specify the
stack size or the name of the thread, use this API instead.

[`spawn`]: std::thread::spawn

# Panics

Panics if the OS fails to create a thread; use [`ScopedThreadBuilder::spawn`]
to recover from such errors.

# Examples

```
use crossbeam_utils::thread;

thread::scope(|s| {
    let handle = s.spawn(|_| {
        println!("A child thread is running");
        42
    });

    // Join the thread and retrieve its result.
    let res = handle.join().unwrap();
    assert_eq!(res, 42);
}).unwrap();
```

```rust
fn spawn<'scope, F, T>(self: &'scope Self, f: F) -> ScopedJoinHandle<'scope, T>
```



