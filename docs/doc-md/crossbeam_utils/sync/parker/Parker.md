**crossbeam_utils > sync > parker > Parker**

# Module: sync::parker::Parker

## Contents

**Functions**

- [`into_raw`](#into_raw) - Converts a `Parker` into a raw pointer.
- [`park`](#park) - Blocks the current thread until the token is made available.
- [`park_deadline`](#park_deadline) - Blocks the current thread until the token is made available, or until a certain deadline.
- [`park_timeout`](#park_timeout) - Blocks the current thread until the token is made available, but only for a limited time.

---

## crossbeam_utils::sync::parker::Parker::into_raw

*Function*

Converts a `Parker` into a raw pointer.

# Examples

```
use crossbeam_utils::sync::Parker;

let p = Parker::new();
let raw = Parker::into_raw(p);
# let _ = unsafe { Parker::from_raw(raw) };
```

```rust
fn into_raw(this: Parker) -> *const ()
```



## crossbeam_utils::sync::parker::Parker::park

*Function*

Blocks the current thread until the token is made available.

# Examples

```
use crossbeam_utils::sync::Parker;

let p = Parker::new();
let u = p.unparker().clone();

// Make the token available.
u.unpark();

// Wakes up immediately and consumes the token.
p.park();
```

```rust
fn park(self: &Self)
```



## crossbeam_utils::sync::parker::Parker::park_deadline

*Function*

Blocks the current thread until the token is made available, or until a certain deadline.

# Examples

```
use std::time::{Duration, Instant};
use crossbeam_utils::sync::Parker;

let p = Parker::new();
let deadline = Instant::now() + Duration::from_millis(500);

// Waits for the token to become available, but will not wait longer than 500 ms.
p.park_deadline(deadline);
```

```rust
fn park_deadline(self: &Self, deadline: Instant)
```



## crossbeam_utils::sync::parker::Parker::park_timeout

*Function*

Blocks the current thread until the token is made available, but only for a limited time.

# Examples

```
use std::time::Duration;
use crossbeam_utils::sync::Parker;

let p = Parker::new();

// Waits for the token to become available, but will not wait longer than 500 ms.
p.park_timeout(Duration::from_millis(500));
```

```rust
fn park_timeout(self: &Self, timeout: Duration)
```



