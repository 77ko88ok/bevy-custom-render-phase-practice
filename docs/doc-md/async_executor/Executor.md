**async_executor > Executor**

# Module: Executor

## Contents

**Functions**

- [`spawn`](#spawn) - Spawns a task onto the executor.

---

## async_executor::Executor::spawn

*Function*

Spawns a task onto the executor.

# Examples

```
use async_executor::Executor;

let ex = Executor::new();

let task = ex.spawn(async {
    println!("Hello world");
});
```

```rust
fn spawn<T, impl Future<Output = T> + Send + 'a>(self: &Self, future: impl Trait) -> Task<T>
```



