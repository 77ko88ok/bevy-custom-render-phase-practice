**bevy_reflect > std_traits > ReflectAdd**

# Module: std_traits::ReflectAdd

## Contents

**Functions**

- [`add`](#add) - Adds two reflected values together, returning the result as a new reflected value.

---

## bevy_reflect::std_traits::ReflectAdd::add

*Function*

Adds two reflected values together, returning the result as a new reflected value.

# Errors

Returns `Err((a, b))` if the types are incompatible.

```rust
fn add(self: &Self, a: Box<dyn PartialReflect>, b: Box<dyn PartialReflect>) -> Result<Box<dyn Reflect>, (Box<dyn PartialReflect>, Box<dyn PartialReflect>)>
```



