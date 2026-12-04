**glam > f64 > dquat > DQuat**

# Module: f64::dquat::DQuat

## Contents

**Functions**

- [`from_rotation_arc`](#from_rotation_arc) - Gets the minimal rotation for transforming `from` to `to`.  The rotation is in the
- [`slerp`](#slerp) - Performs a spherical linear interpolation between `self` and `end`

---

## glam::f64::dquat::DQuat::from_rotation_arc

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
fn from_rotation_arc(from: DVec3, to: DVec3) -> Self
```



## glam::f64::dquat::DQuat::slerp

*Function*

Performs a spherical linear interpolation between `self` and `end`
based on the value `s`.

When `s` is `0.0`, the result will be equal to `self`.  When `s`
is `1.0`, the result will be equal to `end`.

# Panics

Will panic if `self` or `end` are not normalized when `glam_assert` is enabled.

```rust
fn slerp(self: Self, end: Self, s: f64) -> Self
```



