**bevy_reflect > std_traits > ReflectRem**

# Module: std_traits::ReflectRem

## Contents

**Functions**

- [`rem`](#rem) - Computes the remainder of two reflected values, returning the result as

---

## bevy_reflect::std_traits::ReflectRem::rem

*Function*

Computes the remainder of two reflected values, returning the result as
a new reflected value.

# Errors

Returns `Err((a, b))` if the types are incompatible.

```rust
fn rem(self: &Self, a: Box<dyn PartialReflect>, b: Box<dyn PartialReflect>) -> Result<Box<dyn Reflect>, (Box<dyn PartialReflect>, Box<dyn PartialReflect>)>
```



