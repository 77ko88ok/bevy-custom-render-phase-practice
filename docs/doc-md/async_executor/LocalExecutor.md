**async_executor > LocalExecutor**

# Module: LocalExecutor

## Contents

**Functions**

- [`spawn`](#spawn) - Spawns a task onto the executor.

---

## async_executor::LocalExecutor::spawn

*Function*

Spawns a task onto the executor.

# Examples

```
use async_executor::LocalExecutor;

let local_ex = LocalExecutor::new();

let task = local_ex.spawn(async {
    println!("Hello world");
});
```

```rust
fn spawn<T, impl Future<Output = T> + 'a>(self: &Self, future: impl Trait) -> Task<T>
```



