**lock_api > mutex > Mutex**

# Module: mutex::Mutex

## Contents

**Functions**

- [`from_raw`](#from_raw) - Creates a new mutex based on a pre-existing raw mutex.

---

## lock_api::mutex::Mutex::from_raw

*Function*

Creates a new mutex based on a pre-existing raw mutex.

```rust
fn from_raw(raw_mutex: R, val: T) -> Mutex<R, T>
```



