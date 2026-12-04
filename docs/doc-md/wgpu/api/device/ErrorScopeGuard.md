**wgpu > api > device > ErrorScopeGuard**

# Module: api::device::ErrorScopeGuard

## Contents

**Functions**

- [`pop`](#pop) - Pops the error scope.

---

## wgpu::api::device::ErrorScopeGuard::pop

*Function*

Pops the error scope.

Returns a future which resolves to the error captured by this scope, if any.
The pop takes effect immediately; the future does not need to be awaited before doing work that is outside of this error scope.

```rust
fn pop(self: Self) -> impl Trait
```



