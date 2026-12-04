**crossbeam_utils > sync > parker > Unparker**

# Module: sync::parker::Unparker

## Contents

**Functions**

- [`into_raw`](#into_raw) - Converts an `Unparker` into a raw pointer.
- [`unpark`](#unpark) - Atomically makes the token available if it is not already.

---

## crossbeam_utils::sync::parker::Unparker::into_raw

*Function*

Converts an `Unparker` into a raw pointer.

# Examples

```
use crossbeam_utils::sync::{Parker, Unparker};

let p = Parker::new();
let u = p.unparker().clone();
let raw = Unparker::into_raw(u);
# let _ = unsafe { Unparker::from_raw(raw) };
```

```rust
fn into_raw(this: Unparker) -> *const ()
```



## crossbeam_utils::sync::parker::Unparker::unpark

*Function*

Atomically makes the token available if it is not already.

This method will wake up the thread blocked on [`park`] or [`park_timeout`], if there is
any.

# Examples

```
use std::thread;
use std::time::Duration;
use crossbeam_utils::sync::Parker;

let p = Parker::new();
let u = p.unparker().clone();

thread::spawn(move || {
    thread::sleep(Duration::from_millis(500));
    u.unpark();
});

// Wakes up when `u.unpark()` provides the token.
p.park();
# std::thread::sleep(std::time::Duration::from_millis(500)); // wait for background threads closed: https://github.com/rust-lang/miri/issues/1371
```

[`park`]: Parker::park
[`park_timeout`]: Parker::park_timeout

```rust
fn unpark(self: &Self)
```



