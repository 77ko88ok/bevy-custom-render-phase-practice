**bevy_reflect > std_traits > ReflectMulAssign**

# Module: std_traits::ReflectMulAssign

## Contents

**Functions**

- [`mul_assign`](#mul_assign) - Multiplies a reflected value by another reflected value in place.

---

## bevy_reflect::std_traits::ReflectMulAssign::mul_assign

*Function*

Multiplies a reflected value by another reflected value in place.

# Errors

- Returns `Err(None)` if the first argument is of an incompatible type.
- Returns `Err(Some(b))` if the second argument is of an incompatible type.

```rust
fn mul_assign(self: &Self, a: & mut dyn Reflect, b: Box<dyn PartialReflect>) -> Result<(), Option<Box<dyn PartialReflect>>>
```



