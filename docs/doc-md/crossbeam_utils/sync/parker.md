**crossbeam_utils > sync > parker**

# Module: sync::parker

## Contents

**Structs**

- [`Parker`](#parker) - A thread parking primitive.
- [`Unparker`](#unparker) - Unparks a thread parked by the associated [`Parker`].

---

## crossbeam_utils::sync::parker::Parker

*Struct*

A thread parking primitive.

Conceptually, each `Parker` has an associated token which is initially not present:

* The [`park`] method blocks the current thread unless or until the token is available, at
  which point it automatically consumes the token.

* The [`park_timeout`] and [`park_deadline`] methods work the same as [`park`], but block for
  a specified maximum time.

* The [`unpark`] method atomically makes the token available if it wasn't already. Because the
  token is initially absent, [`unpark`] followed by [`park`] will result in the second call
  returning immediately.

In other words, each `Parker` acts a bit like a spinlock that can be locked and unlocked using
[`park`] and [`unpark`].

# Examples

```
use std::thread;
use std::time::Duration;
use crossbeam_utils::sync::Parker;

let p = Parker::new();
let u = p.unparker().clone();

// Make the token available.
u.unpark();
// Wakes up immediately and consumes the token.
p.park();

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
[`park_deadline`]: Parker::park_deadline
[`unpark`]: Unparker::unpark

**Methods:**

- `fn new() -> Parker` - Creates a new `Parker`.
- `fn park(self: &Self)` - Blocks the current thread until the token is made available.
- `fn park_timeout(self: &Self, timeout: Duration)` - Blocks the current thread until the token is made available, but only for a limited time.
- `fn park_deadline(self: &Self, deadline: Instant)` - Blocks the current thread until the token is made available, or until a certain deadline.
- `fn unparker(self: &Self) -> &Unparker` - Returns a reference to an associated [`Unparker`].
- `fn into_raw(this: Parker) -> *const ()` - Converts a `Parker` into a raw pointer.
- `fn from_raw(ptr: *const ()) -> Parker` - Converts a raw pointer into a `Parker`.

**Traits:** Send

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> Self`



## crossbeam_utils::sync::parker::Unparker

*Struct*

Unparks a thread parked by the associated [`Parker`].

**Methods:**

- `fn unpark(self: &Self)` - Atomically makes the token available if it is not already.
- `fn into_raw(this: Unparker) -> *const ()` - Converts an `Unparker` into a raw pointer.
- `fn from_raw(ptr: *const ()) -> Unparker` - Converts a raw pointer into an `Unparker`.

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Unparker`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



