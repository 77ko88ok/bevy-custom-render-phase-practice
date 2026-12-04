**crossbeam_utils > backoff > Backoff**

# Module: backoff::Backoff

## Contents

**Functions**

- [`is_completed`](#is_completed) - Returns `true` if exponential backoff has completed and blocking the thread is advised.
- [`spin`](#spin) - Backs off in a lock-free loop.

---

## crossbeam_utils::backoff::Backoff::is_completed

*Function*

Returns `true` if exponential backoff has completed and blocking the thread is advised.

# Examples

Waiting for an [`AtomicBool`] to become `true` and parking the thread after a long wait:

```
use crossbeam_utils::Backoff;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering::SeqCst;
use std::thread;
use std::time::Duration;

fn blocking_wait(ready: &AtomicBool) {
    let backoff = Backoff::new();
    while !ready.load(SeqCst) {
        if backoff.is_completed() {
            thread::park();
        } else {
            backoff.snooze();
        }
    }
}

let ready = Arc::new(AtomicBool::new(false));
let ready2 = ready.clone();
let waiter = thread::current();

thread::spawn(move || {
    thread::sleep(Duration::from_millis(100));
    ready2.store(true, SeqCst);
    waiter.unpark();
});

assert_eq!(ready.load(SeqCst), false);
blocking_wait(&ready);
assert_eq!(ready.load(SeqCst), true);
# std::thread::sleep(std::time::Duration::from_millis(500)); // wait for background threads closed: https://github.com/rust-lang/miri/issues/1371
```

[`AtomicBool`]: std::sync::atomic::AtomicBool

```rust
fn is_completed(self: &Self) -> bool
```



## crossbeam_utils::backoff::Backoff::spin

*Function*

Backs off in a lock-free loop.

This method should be used when we need to retry an operation because another thread made
progress.

The processor may yield using the *YIELD* or *PAUSE* instruction.

# Examples

Backing off in a lock-free loop:

```
use crossbeam_utils::Backoff;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering::SeqCst;

fn fetch_mul(a: &AtomicUsize, b: usize) -> usize {
    let backoff = Backoff::new();
    loop {
        let val = a.load(SeqCst);
        if a.compare_exchange(val, val.wrapping_mul(b), SeqCst, SeqCst).is_ok() {
            return val;
        }
        backoff.spin();
    }
}

let a = AtomicUsize::new(7);
assert_eq!(fetch_mul(&a, 8), 7);
assert_eq!(a.load(SeqCst), 56);
```

```rust
fn spin(self: &Self)
```



