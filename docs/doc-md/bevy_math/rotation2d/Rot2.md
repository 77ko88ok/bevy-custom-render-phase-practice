**bevy_math > rotation2d > Rot2**

# Module: rotation2d::Rot2

## Contents

**Functions**

- [`length`](#length) - Computes the length or norm of the complex number used to represent the rotation.
- [`nlerp`](#nlerp) - Performs a linear interpolation between `self` and `rhs` based on
- [`slerp`](#slerp) - Performs a spherical linear interpolation between `self` and `end`

---

## bevy_math::rotation2d::Rot2::length

*Function*

Computes the length or norm of the complex number used to represent the rotation.

The length is typically expected to be `1.0`. Unexpectedly denormalized rotations
can be a result of incorrect construction or floating point error caused by
successive operations.

```rust
fn length(self: Self) -> f32
```



## bevy_math::rotation2d::Rot2::nlerp

*Function*

Performs a linear interpolation between `self` and `rhs` based on
the value `s`, and normalizes the rotation afterwards.

When `s == 0.0`, the result will be equal to `self`.
When `s == 1.0`, the result will be equal to `rhs`.

This is slightly more efficient than [`slerp`](Self::slerp), and produces a similar result
when the difference between the two rotations is small. At larger differences,
the result resembles a kind of ease-in-out effect.

If you would like the angular velocity to remain constant, consider using [`slerp`](Self::slerp) instead.

# Details

`nlerp` corresponds to computing an angle for a point at position `s` on a line drawn
between the endpoints of the arc formed by `self` and `rhs` on a unit circle,
and normalizing the result afterwards.

Note that if the angles are opposite like 0 and π, the line will pass through the origin,
and the resulting angle will always be either `self` or `rhs` depending on `s`.
If `s` happens to be `0.5` in this case, a valid rotation cannot be computed, and `self`
will be returned as a fallback.

# Example

```
# use bevy_math::Rot2;
#
let rot1 = Rot2::IDENTITY;
let rot2 = Rot2::degrees(135.0);

let result1 = rot1.nlerp(rot2, 1.0 / 3.0);
assert_eq!(result1.as_degrees(), 28.675055);

let result2 = rot1.nlerp(rot2, 0.5);
assert_eq!(result2.as_degrees(), 67.5);
```

```rust
fn nlerp(self: Self, end: Self, s: f32) -> Self
```



## bevy_math::rotation2d::Rot2::slerp

*Function*

Performs a spherical linear interpolation between `self` and `end`
based on the value `s`.

This corresponds to interpolating between the two angles at a constant angular velocity.

When `s == 0.0`, the result will be equal to `self`.
When `s == 1.0`, the result will be equal to `rhs`.

If you would like the rotation to have a kind of ease-in-out effect, consider
using the slightly more efficient [`nlerp`](Self::nlerp) instead.

# Example

```
# use bevy_math::Rot2;
#
let rot1 = Rot2::IDENTITY;
let rot2 = Rot2::degrees(135.0);

let result1 = rot1.slerp(rot2, 1.0 / 3.0);
assert_eq!(result1.as_degrees(), 45.0);

let result2 = rot1.slerp(rot2, 0.5);
assert_eq!(result2.as_degrees(), 67.5);
```

```rust
fn slerp(self: Self, end: Self, s: f32) -> Self
```



