**async_lock > mutex > Mutex**

# Module: mutex::Mutex

## Contents

**Functions**

- [`lock`](#lock) - Acquires the mutex.
- [`lock_arc`](#lock_arc) - Acquires the mutex and clones a reference to it.

---

## async_lock::mutex::Mutex::lock

*Function*

Acquires the mutex.

Returns a guard that releases the mutex when dropped.

# Examples

```
# futures_lite::future::block_on(async {
use async_lock::Mutex;

let mutex = Mutex::new(10);
let guard = mutex.lock().await;
assert_eq!(*guard, 10);
# })
```

```rust
fn lock(self: &Self) -> Lock<T>
```



## async_lock::mutex::Mutex::lock_arc

*Function*

Acquires the mutex and clones a reference to it.

Returns an owned guard that releases the mutex when dropped.

# Examples

```
# futures_lite::future::block_on(async {
use async_lock::Mutex;
use std::sync::Arc;

let mutex = Arc::new(Mutex::new(10));
let guard = mutex.lock_arc().await;
assert_eq!(*guard, 10);
# })
```

```rust
fn lock_arc(self: &Arc<Self>) -> LockArc<T>
```



