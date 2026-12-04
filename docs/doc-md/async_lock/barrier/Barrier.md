**async_lock > barrier > Barrier**

# Module: barrier::Barrier

## Contents

**Functions**

- [`wait`](#wait) - Blocks the current task until all tasks reach this point.

---

## async_lock::barrier::Barrier::wait

*Function*

Blocks the current task until all tasks reach this point.

Barriers are reusable after all tasks have synchronized, and can be used continuously.

Returns a [`BarrierWaitResult`] indicating whether this task is the "leader", meaning the
last task to call this method.

# Examples

```
use async_lock::Barrier;
use futures_lite::future;
use std::sync::Arc;
use std::thread;

let barrier = Arc::new(Barrier::new(5));

for _ in 0..5 {
    let b = barrier.clone();
    thread::spawn(move || {
        future::block_on(async {
            // The same messages will be printed together.
            // There will NOT be interleaving of "before" and "after".
            println!("before wait");
            b.wait().await;
            println!("after wait");
        });
    });
}
```

```rust
fn wait(self: &Self) -> BarrierWait
```



