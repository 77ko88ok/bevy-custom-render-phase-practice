**spin > rwlock > RwLock**

# Module: rwlock::RwLock

## Contents

**Functions**

- [`try_write`](#try_write) - Attempt to lock this rwlock with exclusive write access.

---

## spin::rwlock::RwLock::try_write

*Function*

Attempt to lock this rwlock with exclusive write access.

This function does not ever block, and it will return `None` if a call
to `write` would otherwise block. If successful, an RAII guard is
returned.

```
let mylock = spin::RwLock::new(0);
{
    match mylock.try_write() {
        Some(mut data) => {
            // The lock is now locked and the data can be written
            *data += 1;
            // The lock is implicitly dropped
        },
        None => (), // no cigar
    };
}
```

```rust
fn try_write(self: &Self) -> Option<RwLockWriteGuard<T, R>>
```



