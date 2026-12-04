**lock_api > rwlock > RwLock**

# Module: rwlock::RwLock

## Contents

**Functions**

- [`from_raw`](#from_raw) - Creates a new new instance of an `RwLock<T>` based on a pre-existing

---

## lock_api::rwlock::RwLock::from_raw

*Function*

Creates a new new instance of an `RwLock<T>` based on a pre-existing
`RawRwLock<T>`.

```rust
fn from_raw(raw_rwlock: R, val: T) -> RwLock<R, T>
```



