**bevy_reflect > std_traits > ReflectDivAssign**

# Module: std_traits::ReflectDivAssign

## Contents

**Functions**

- [`div_assign`](#div_assign) - Divides a reflected value by another reflected value in place.

---

## bevy_reflect::std_traits::ReflectDivAssign::div_assign

*Function*

Divides a reflected value by another reflected value in place.

# Errors

- Returns `Err(None)` if the first argument is of an incompatible type.
- Returns `Err(Some(b))` if the second argument is of an incompatible type.

```rust
fn div_assign(self: &Self, a: & mut dyn Reflect, b: Box<dyn PartialReflect>) -> Result<(), Option<Box<dyn PartialReflect>>>
```



