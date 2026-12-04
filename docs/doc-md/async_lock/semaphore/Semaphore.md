**async_lock > semaphore > Semaphore**

# Module: semaphore::Semaphore

## Contents

**Functions**

- [`acquire`](#acquire) - Waits for a permit for a concurrent operation.
- [`acquire_arc`](#acquire_arc) - Waits for an owned permit for a concurrent operation.

---

## async_lock::semaphore::Semaphore::acquire

*Function*

Waits for a permit for a concurrent operation.

Returns a guard that releases the permit when dropped.

# Examples

```
# futures_lite::future::block_on(async {
use async_lock::Semaphore;

let s = Semaphore::new(2);
let guard = s.acquire().await;
# });
```

```rust
fn acquire(self: &Self) -> Acquire
```



## async_lock::semaphore::Semaphore::acquire_arc

*Function*

Waits for an owned permit for a concurrent operation.

Returns a guard that releases the permit when dropped.

# Examples

```
# futures_lite::future::block_on(async {
use async_lock::Semaphore;
use std::sync::Arc;

let s = Arc::new(Semaphore::new(2));
let guard = s.acquire_arc().await;
# });
```

```rust
fn acquire_arc(self: &Arc<Self>) -> AcquireArc
```



