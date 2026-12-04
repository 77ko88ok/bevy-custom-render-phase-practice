**glam > f32 > sse2 > quat > Quat**

# Module: f32::sse2::quat::Quat

## Contents

**Functions**

- [`from_rotation_arc`](#from_rotation_arc) - Gets the minimal rotation for transforming `from` to `to`.  The rotation is in the
- [`slerp`](#slerp) - Performs a spherical linear interpolation between `self` and `end`

---

## glam::f32::sse2::quat::Quat::from_rotation_arc

*Function*

Gets the minimal rotation for transforming `from` to `to`.  The rotation is in the
plane spanned by the two vectors.  Will rotate at most 180 degrees.

The inputs must be unit vectors.

`from_rotation_arc(from, to) * from ≈ to`.

For near-singular cases (from≈to and from≈-to) the current implementation
is only accurate to about 0.001 (for `f32`).

# Panics

Will panic if `from` or `to` are not normalized when `glam_assert` is enabled.

```rust
fn from_rotation_arc(from: Vec3, to: Vec3) -> Self
```



## glam::f32::sse2::quat::Quat::slerp

*Function*

Performs a spherical linear interpolation between `self` and `end`
based on the value `s`.

When `s` is `0.0`, the result will be equal to `self`.  When `s`
is `1.0`, the result will be equal to `end`.

# Panics

Will panic if `self` or `end` are not normalized when `glam_assert` is enabled.

```rust
fn slerp(self: Self, end: Self, s: f32) -> Self
```



