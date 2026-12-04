**bevy_reflect > std_traits > ReflectMul**

# Module: std_traits::ReflectMul

## Contents

**Functions**

- [`mul`](#mul) - Multiplies two reflected values, returning the result as a new reflected value.

---

## bevy_reflect::std_traits::ReflectMul::mul

*Function*

Multiplies two reflected values, returning the result as a new reflected value.

# Errors

Returns `Err((a, b))` if the types are incompatible.

```rust
fn mul(self: &Self, a: Box<dyn PartialReflect>, b: Box<dyn PartialReflect>) -> Result<Box<dyn Reflect>, (Box<dyn PartialReflect>, Box<dyn PartialReflect>)>
```



