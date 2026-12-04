**bevy_reflect > std_traits > ReflectSubAssign**

# Module: std_traits::ReflectSubAssign

## Contents

**Functions**

- [`sub_assign`](#sub_assign) - Subtracts a reflected value from another reflected value in place.

---

## bevy_reflect::std_traits::ReflectSubAssign::sub_assign

*Function*

Subtracts a reflected value from another reflected value in place.

# Errors

- Returns `Err(None)` if the first argument is of an incompatible type.
- Returns `Err(Some(b))` if the second argument is of an incompatible type.

```rust
fn sub_assign(self: &Self, a: & mut dyn Reflect, b: Box<dyn PartialReflect>) -> Result<(), Option<Box<dyn PartialReflect>>>
```



