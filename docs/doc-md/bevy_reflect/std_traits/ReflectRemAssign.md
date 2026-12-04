**bevy_reflect > std_traits > ReflectRemAssign**

# Module: std_traits::ReflectRemAssign

## Contents

**Functions**

- [`rem_assign`](#rem_assign) - Computes the remainder of a reflected value by another reflected value in place.

---

## bevy_reflect::std_traits::ReflectRemAssign::rem_assign

*Function*

Computes the remainder of a reflected value by another reflected value in place.

# Errors

- Returns `Err(None)` if the first argument is of an incompatible type.
- Returns `Err(Some(b))` if the second argument is of an incompatible type.

```rust
fn rem_assign(self: &Self, a: & mut dyn Reflect, b: Box<dyn PartialReflect>) -> Result<(), Option<Box<dyn PartialReflect>>>
```



