**crossbeam_utils > thread**

# Module: thread

## Contents

**Structs**

- [`Scope`](#scope) - A scope for spawning threads.
- [`ScopedJoinHandle`](#scopedjoinhandle) - A handle that can be used to join its scoped thread.
- [`ScopedThreadBuilder`](#scopedthreadbuilder) - Configures the properties of a new thread.

**Functions**

- [`scope`](#scope) - Creates a new scope for spawning threads.

---

## crossbeam_utils::thread::Scope

*Struct*

A scope for spawning threads.

**Generic Parameters:**
- 'env

**Methods:**

- `fn spawn<'scope, F, T>(self: &'scope Self, f: F) -> ScopedJoinHandle<'scope, T>` - Spawns a scoped thread.
- `fn builder<'scope>(self: &'scope Self) -> ScopedThreadBuilder<'scope, 'env>` - Creates a builder that can configure a thread before spawning.

**Traits:** Sync

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## crossbeam_utils::thread::ScopedJoinHandle

*Struct*

A handle that can be used to join its scoped thread.

This struct is created by the [`Scope::spawn`] method and the
[`ScopedThreadBuilder::spawn`] method.

**Generic Parameters:**
- 'scope
- T

**Methods:**

- `fn join(self: Self) -> thread::Result<T>` - Waits for the thread to finish and returns its result.
- `fn thread(self: &Self) -> &thread::Thread` - Returns a handle to the underlying thread.

**Traits:** Send, Sync

**Trait Implementations:**

- **AsRawHandle**
  - `fn as_raw_handle(self: &Self) -> RawHandle`
- **IntoRawHandle**
  - `fn into_raw_handle(self: Self) -> RawHandle`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## crossbeam_utils::thread::ScopedThreadBuilder

*Struct*

Configures the properties of a new thread.

The two configurable properties are:

- [`name`]: Specifies an [associated name for the thread][naming-threads].
- [`stack_size`]: Specifies the [desired stack size for the thread][stack-size].

The [`spawn`] method will take ownership of the builder and return an [`io::Result`] of the
thread handle with the given configuration.

The [`Scope::spawn`] method uses a builder with default configuration and unwraps its return
value. You may want to use this builder when you want to recover from a failure to launch a
thread.

# Examples

```
use crossbeam_utils::thread;

thread::scope(|s| {
    s.builder()
        .spawn(|_| println!("Running a child thread"))
        .unwrap();
}).unwrap();
```

[`name`]: ScopedThreadBuilder::name
[`stack_size`]: ScopedThreadBuilder::stack_size
[`spawn`]: ScopedThreadBuilder::spawn
[`io::Result`]: std::io::Result
[naming-threads]: std::thread#naming-threads
[stack-size]: std::thread#stack-size

**Generic Parameters:**
- 'scope
- 'env

**Methods:**

- `fn name(self: Self, name: String) -> ScopedThreadBuilder<'scope, 'env>` - Sets the name for the new thread.
- `fn stack_size(self: Self, size: usize) -> ScopedThreadBuilder<'scope, 'env>` - Sets the size of the stack for the new thread.
- `fn spawn<F, T>(self: Self, f: F) -> io::Result<ScopedJoinHandle<'scope, T>>` - Spawns a scoped thread with this configuration.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## crossbeam_utils::thread::scope

*Function*

Creates a new scope for spawning threads.

All child threads that haven't been manually joined will be automatically joined just before
this function invocation ends. If all joined threads have successfully completed, `Ok` is
returned with the return value of `f`. If any of the joined threads has panicked, an `Err` is
returned containing errors from panicked threads. Note that if panics are implemented by
aborting the process, no error is returned; see the notes of [std::panic::catch_unwind].

**Note:** Since Rust 1.63, this function is soft-deprecated in favor of the more efficient [`std::thread::scope`].

# Examples

```
use crossbeam_utils::thread;

let var = vec![1, 2, 3];

thread::scope(|s| {
    s.spawn(|_| {
        println!("A child thread borrowing `var`: {:?}", var);
    });
}).unwrap();
```

```rust
fn scope<'env, F, R>(f: F) -> thread::Result<R>
```



