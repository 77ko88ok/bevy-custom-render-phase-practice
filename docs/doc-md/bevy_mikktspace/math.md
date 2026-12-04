**bevy_mikktspace > math**

# Module: math

## Contents

**Traits**

- [`Ops`](#ops) - Provides the math operations required by the tangent space algorithm but which

---

## bevy_mikktspace::math::Ops

*Trait*

Provides the math operations required by the tangent space algorithm but which
aren't included in Rust's [`core`] crate.
With the `std` feature enabled, a (default) implementation is provided.

**Methods:**

- `sqrt`: Provides a [`sqrt`] implementation for [`f32`].
- `acos`: Provides a [`acos`] implementation for [`f32`].



