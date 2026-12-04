**windows_threading > pool > Pool**

# Module: pool::Pool

## Contents

**Functions**

- [`scope`](#scope) - Create a scope for submitting closures.

---

## windows_threading::pool::Pool::scope

*Function*

Create a scope for submitting closures.

Within this scope local variables can be sent to the pool thread for execution.
This is possible because `scope` will wait for all submitted closures to finish before returning,
Note however that it will also wait for closures that were submitted from other threads.

```rust
fn scope<'env, F>(self: &Self, f: F)
```



