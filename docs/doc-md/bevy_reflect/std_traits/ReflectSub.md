**bevy_reflect > std_traits > ReflectSub**

# Module: std_traits::ReflectSub

## Contents

**Functions**

- [`sub`](#sub) - Subtracts two reflected values, returning the result as a new reflected value.

---

## bevy_reflect::std_traits::ReflectSub::sub

*Function*

Subtracts two reflected values, returning the result as a new reflected value.

# Errors

Returns `Err((a, b))` if the types are incompatible.

```rust
fn sub(self: &Self, a: Box<dyn PartialReflect>, b: Box<dyn PartialReflect>) -> Result<Box<dyn Reflect>, (Box<dyn PartialReflect>, Box<dyn PartialReflect>)>
```



