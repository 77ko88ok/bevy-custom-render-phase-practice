**bevy_reflect > std_traits > ReflectAddAssign**

# Module: std_traits::ReflectAddAssign

## Contents

**Functions**

- [`add_assign`](#add_assign) - Adds a reflected value to another reflected value in place.

---

## bevy_reflect::std_traits::ReflectAddAssign::add_assign

*Function*

Adds a reflected value to another reflected value in place.

# Errors

- Returns `Err(None)` if the first argument is of an incompatible type.
- Returns `Err(Some(b))` if the second argument is of an incompatible type.

```rust
fn add_assign(self: &Self, a: & mut dyn Reflect, b: Box<dyn PartialReflect>) -> Result<(), Option<Box<dyn PartialReflect>>>
```



