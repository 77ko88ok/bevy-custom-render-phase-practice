**bevy_reflect > std_traits > ReflectDiv**

# Module: std_traits::ReflectDiv

## Contents

**Functions**

- [`div`](#div) - Divides two reflected values, returning the result as a new reflected value.

---

## bevy_reflect::std_traits::ReflectDiv::div

*Function*

Divides two reflected values, returning the result as a new reflected value.

# Errors

Returns `Err((a, b))` if the types are incompatible.

```rust
fn div(self: &Self, a: Box<dyn PartialReflect>, b: Box<dyn PartialReflect>) -> Result<Box<dyn Reflect>, (Box<dyn PartialReflect>, Box<dyn PartialReflect>)>
```



