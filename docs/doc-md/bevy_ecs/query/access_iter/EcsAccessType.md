**bevy_ecs > query > access_iter > EcsAccessType**

# Module: query::access_iter::EcsAccessType

## Contents

**Functions**

- [`is_compatible`](#is_compatible) - Returns `Ok(())` if `self` and `other` are compatible. Returns a [`AccessConflictError`] otherwise.

---

## bevy_ecs::query::access_iter::EcsAccessType::is_compatible

*Function*

Returns `Ok(())` if `self` and `other` are compatible. Returns a [`AccessConflictError`] otherwise.

```rust
fn is_compatible(self: &Self, other: Self) -> Result<(), AccessConflictError>
```



