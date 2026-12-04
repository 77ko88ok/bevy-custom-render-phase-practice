**crossbeam_utils > thread > ScopedThreadBuilder**

# Module: thread::ScopedThreadBuilder

## Contents

**Functions**

- [`name`](#name) - Sets the name for the new thread.
- [`spawn`](#spawn) - Spawns a scoped thread with this configuration.
- [`stack_size`](#stack_size) - Sets the size of the stack for the new thread.

---

## crossbeam_utils::thread::ScopedThreadBuilder::name

*Function*

Sets the name for the new thread.

The name must not contain null bytes (`\0`).

For more information about named threads, see [here][naming-threads].

# Examples

```
use crossbeam_utils::thread;
use std::thread::current;

thread::scope(|s| {
    s.builder()
        .name("my thread".to_string())
        .spawn(|_| assert_eq!(current().name(), Some("my thread")))
        .unwrap();
}).unwrap();
```

[naming-threads]: std::thread#naming-threads

```rust
fn name(self: Self, name: String) -> ScopedThreadBuilder<'scope, 'env>
```



## crossbeam_utils::thread::ScopedThreadBuilder::spawn

*Function*

Spawns a scoped thread with this configuration.

The scoped thread is passed a reference to this scope as an argument, which can be used for
spawning nested threads.

The returned handle can be used to manually join the thread before the scope exits.

# Errors

Unlike the [`Scope::spawn`] method, this method yields an
[`io::Result`] to capture any failure to create the thread at
the OS level.

[`io::Result`]: std::io::Result

# Panics

Panics if a thread name was set and it contained null bytes.

# Examples

```
use crossbeam_utils::thread;

thread::scope(|s| {
    let handle = s.builder()
        .spawn(|_| {
            println!("A child thread is running");
            42
        })
        .unwrap();

    // Join the thread and retrieve its result.
    let res = handle.join().unwrap();
    assert_eq!(res, 42);
}).unwrap();
```

```rust
fn spawn<F, T>(self: Self, f: F) -> io::Result<ScopedJoinHandle<'scope, T>>
```



## crossbeam_utils::thread::ScopedThreadBuilder::stack_size

*Function*

Sets the size of the stack for the new thread.

The stack size is measured in bytes.

For more information about the stack size for threads, see [here][stack-size].

# Examples

```
use crossbeam_utils::thread;

thread::scope(|s| {
    s.builder()
        .stack_size(32 * 1024)
        .spawn(|_| println!("Running a child thread"))
        .unwrap();
}).unwrap();
```

[stack-size]: std::thread#stack-size

```rust
fn stack_size(self: Self, size: usize) -> ScopedThreadBuilder<'scope, 'env>
```



