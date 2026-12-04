**lock_api > remutex > ReentrantMutex**

# Module: remutex::ReentrantMutex

## Contents

**Functions**

- [`from_raw`](#from_raw) - Creates a new reentrant mutex based on a pre-existing raw mutex and a

---

## lock_api::remutex::ReentrantMutex::from_raw

*Function*

Creates a new reentrant mutex based on a pre-existing raw mutex and a
helper to get the thread ID.

```rust
fn from_raw(raw_mutex: R, get_thread_id: G, val: T) -> ReentrantMutex<R, G, T>
```



