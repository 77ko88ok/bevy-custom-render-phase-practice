**bevy_tasks > futures**

# Module: futures

## Contents

**Functions**

- [`check_ready`](#check_ready) - Polls a future once, and returns the output if ready
- [`now_or_never`](#now_or_never) - Consumes a future, polls it once, and immediately returns the output

---

## bevy_tasks::futures::check_ready

*Function*

Polls a future once, and returns the output if ready
or returns `None` if it wasn't ready yet.

```rust
fn check_ready<F>(future: & mut F) -> Option<<F as >::Output>
```



## bevy_tasks::futures::now_or_never

*Function*

Consumes a future, polls it once, and immediately returns the output
or returns `None` if it wasn't ready yet.

This will cancel the future if it's not ready.

```rust
fn now_or_never<F>(future: F) -> Option<<F as >::Output>
```



