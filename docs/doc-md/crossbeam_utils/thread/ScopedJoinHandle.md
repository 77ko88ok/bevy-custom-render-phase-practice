**crossbeam_utils > thread > ScopedJoinHandle**

# Module: thread::ScopedJoinHandle

## Contents

**Functions**

- [`join`](#join) - Waits for the thread to finish and returns its result.

---

## crossbeam_utils::thread::ScopedJoinHandle::join

*Function*

Waits for the thread to finish and returns its result.

If the child thread panics, an error is returned. Note that if panics are implemented by
aborting the process, no error is returned; see the notes of [std::panic::catch_unwind].

# Panics

This function may panic on some platforms if a thread attempts to join itself or otherwise
may create a deadlock with joining threads.

# Examples

```
use crossbeam_utils::thread;

thread::scope(|s| {
    let handle1 = s.spawn(|_| println!("I'm a happy thread :)"));
    let handle2 = s.spawn(|_| panic!("I'm a sad thread :("));

    // Join the first thread and verify that it succeeded.
    let res = handle1.join();
    assert!(res.is_ok());

    // Join the second thread and verify that it panicked.
    let res = handle2.join();
    assert!(res.is_err());
}).unwrap();
```

```rust
fn join(self: Self) -> thread::Result<T>
```



