**windows_threading**

# Module: windows_threading

## Contents

**Functions**

- [`for_each`](#for_each) - Calls the closure on each element of the iterator in parallel, waiting for all closures to finish.
- [`sleep`](#sleep) - Suspends the execution of the current thread until the time-out interval elapses.
- [`submit`](#submit) - Submit the closure to the default thread pool.
- [`thread_id`](#thread_id) - The thread identifier of the calling thread.

---

## windows_threading::for_each

*Function*

Calls the closure on each element of the iterator in parallel, waiting for all closures to finish.

* The closure does not require `'static` lifetime since the `for_each` function bounds the lifetime of all submitted closures.
* The closure must be `Sync` as multiple threads will refer to it.
* The iterator items must be `Send` as they will be sent from one thread to another.

```rust
fn for_each<I, F, T>(i: I, f: F)
```



## windows_threading::sleep

*Function*

Suspends the execution of the current thread until the time-out interval elapses.

```rust
fn sleep(milliseconds: u32)
```



## windows_threading::submit

*Function*

Submit the closure to the default thread pool.

* The closure must have `'static` lifetime as the thread may outlive the lifetime in which `submit` is called.
* The closure must be `Send` as it will be sent to another thread for execution.

```rust
fn submit<F>(f: F)
```



## windows_threading::thread_id

*Function*

The thread identifier of the calling thread.

```rust
fn thread_id() -> u32
```



