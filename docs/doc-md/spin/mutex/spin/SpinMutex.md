**spin > mutex > spin > SpinMutex**

# Module: mutex::spin::SpinMutex

## Contents

**Functions**

- [`try_lock`](#try_lock) - Try to lock this [`SpinMutex`], returning a lock guard if successful.

---

## spin::mutex::spin::SpinMutex::try_lock

*Function*

Try to lock this [`SpinMutex`], returning a lock guard if successful.

# Example

```
let lock = spin::mutex::SpinMutex::<_>::new(42);

let maybe_guard = lock.try_lock();
assert!(maybe_guard.is_some());

// `maybe_guard` is still held, so the second call fails
let maybe_guard2 = lock.try_lock();
assert!(maybe_guard2.is_none());
```

```rust
fn try_lock(self: &Self) -> Option<SpinMutexGuard<T, R>>
```



