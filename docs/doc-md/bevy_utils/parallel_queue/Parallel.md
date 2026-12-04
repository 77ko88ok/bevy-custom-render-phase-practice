**bevy_utils > parallel_queue > Parallel**

# Module: parallel_queue::Parallel

## Contents

**Functions**

- [`scope`](#scope) - Retrieves the thread-local value for the current thread and runs `f` on it.

---

## bevy_utils::parallel_queue::Parallel::scope

*Function*

Retrieves the thread-local value for the current thread and runs `f` on it.

If there is no thread-local value, it will be initialized to its default.

```rust
fn scope<R, impl FnOnce(&mut T) -> R>(self: &Self, f: impl Trait) -> R
```



