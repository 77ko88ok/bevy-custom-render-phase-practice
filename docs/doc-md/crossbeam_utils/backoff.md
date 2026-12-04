**crossbeam_utils > backoff**

# Module: backoff

## Contents

**Structs**

- [`Backoff`](#backoff) - Performs exponential backoff in spin loops.

---

## crossbeam_utils::backoff::Backoff

*Struct*

Performs exponential backoff in spin loops.

Backing off in spin loops reduces contention and improves overall performance.

This primitive can execute *YIELD* and *PAUSE* instructions, yield the current thread to the OS
scheduler, and tell when is a good time to block the thread using a different synchronization
mechanism. Each step of the back off procedure takes roughly twice as long as the previous
step.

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
```

Waiting for an [`AtomicBool`] to become `true`:

```
use crossbeam_utils::Backoff;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering::SeqCst;

fn spin_wait(ready: &AtomicBool) {
    let backoff = Backoff::new();
    while !ready.load(SeqCst) {
        backoff.snooze();
    }
}
```

Waiting for an [`AtomicBool`] to become `true` and parking the thread after a long wait.
Note that whoever sets the atomic variable to `true` must notify the parked thread by calling
[`unpark()`]:

```
use crossbeam_utils::Backoff;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering::SeqCst;
use std::thread;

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
```

[`is_completed`]: Backoff::is_completed
[`std::thread::park()`]: std::thread::park
[`Condvar`]: std::sync::Condvar
[`AtomicBool`]: std::sync::atomic::AtomicBool
[`unpark()`]: std::thread::Thread::unpark

**Methods:**

- `fn new() -> Self` - Creates a new `Backoff`.
- `fn reset(self: &Self)` - Resets the `Backoff`.
- `fn spin(self: &Self)` - Backs off in a lock-free loop.
- `fn snooze(self: &Self)` - Backs off in a blocking loop.
- `fn is_completed(self: &Self) -> bool` - Returns `true` if exponential backoff has completed and blocking the thread is advised.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> Backoff`



