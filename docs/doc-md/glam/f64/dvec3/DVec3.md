**glam > f64 > dvec3 > DVec3**

# Module: f64::dvec3::DVec3

## Contents

**Functions**

- [`angle_between`](#angle_between) - Returns the angle (in radians) between two vectors in the range `[0, +π]`.
- [`any_orthonormal_vector`](#any_orthonormal_vector) - Returns any unit vector that is orthogonal to the given one.
- [`lerp`](#lerp) - Performs a linear interpolation between `self` and `rhs` based on the value `s`, using the
- [`lerp_monotonic`](#lerp_monotonic) - Performs a linear interpolation between `self` and `rhs` based on the value `s`, using the
- [`normalize_or_zero`](#normalize_or_zero) - Returns `self` normalized to length 1.0 if possible, else returns zero.
- [`rotate_axis`](#rotate_axis) - Rotates around `axis` by `angle` (in radians).
- [`try_normalize`](#try_normalize) - Returns `self` normalized to length 1.0 if possible, else returns `None`.

---

## glam::f64::dvec3::DVec3::angle_between

*Function*

Returns the angle (in radians) between two vectors in the range `[0, +π]`.

For the full rotation between two vectors as a quaternion, see
[`DQuat::from_rotation_arc`].

The inputs do not need to be unit vectors however they must be non-zero.

# Panics

Will panic if `self` or `rhs` has zero length when `glam_assert` is enabled.

```rust
fn angle_between(self: Self, rhs: Self) -> f64
```



## glam::f64::dvec3::DVec3::any_orthonormal_vector

*Function*

Returns any unit vector that is orthogonal to the given one.

The input vector must be unit length.

# Panics

Will panic if `self` is not normalized when `glam_assert` is enabled.

```rust
fn any_orthonormal_vector(self: Self) -> Self
```



## glam::f64::dvec3::DVec3::lerp

*Function*

Performs a linear interpolation between `self` and `rhs` based on the value `s`, using the
form `self * (1.0 - s) + rhs * s`.

When `s` is `0.0`, the result will be equal to `self`. When `s` is `1.0`, the result will
be equal to `rhs`. When `s` is outside of the range `[0, 1]`, the result is linearly
extrapolated.

The result is guaranteed to be `self` at `s == 0.0` and `rhs` at `s == 1.0`, even when the
values differ greatly in magnitude, but it is not monotonic in `s` for nearly equal inputs
and may not preserve equal inputs exactly. Consider [`lerp_monotonic`](Self::lerp_monotonic)
instead when interpolating between values that may be equal or nearly equal.

```rust
fn lerp(self: Self, rhs: Self, s: f64) -> Self
```



## glam::f64::dvec3::DVec3::lerp_monotonic

*Function*

Performs a linear interpolation between `self` and `rhs` based on the value `s`, using the
monotonic form `self + (rhs - self) * s`.

When `s` is `0.0`, the result will be equal to `self`. When `s` is `1.0`, the result will
be equal to `rhs`. When `s` is outside of the range `[0, 1]`, the result is linearly
extrapolated.

Prefer this over [`lerp`](Self::lerp) when interpolating between values that may be equal or
nearly equal: the result is monotonic in `s` and equal inputs are preserved exactly, avoiding
the rounding jitter that [`lerp`](Self::lerp) can introduce. The tradeoff is that
`rhs - self` is evaluated first, so this is less accurate than [`lerp`](Self::lerp) when
`self` and `rhs` differ greatly in magnitude, and overflows to infinity when they have
opposite signs and large magnitudes.

On SIMD back-ends the multiply and add are fused when the target supports it, which has a
single rounding step and can be more accurate than a separate multiply and add.

```rust
fn lerp_monotonic(self: Self, rhs: Self, s: f64) -> Self
```



## glam::f64::dvec3::DVec3::normalize_or_zero

*Function*

Returns `self` normalized to length 1.0 if possible, else returns zero.

In particular, if the input is zero (or very close to zero), or non-finite,
the result of this operation will be zero.

See also [`Self::try_normalize()`].

```rust
fn normalize_or_zero(self: Self) -> Self
```



## glam::f64::dvec3::DVec3::rotate_axis

*Function*

Rotates around `axis` by `angle` (in radians).

The axis must be a unit vector.

# Panics

Will panic if `axis` is not normalized when `glam_assert` is enabled.

```rust
fn rotate_axis(self: Self, axis: Self, angle: f64) -> Self
```



## glam::f64::dvec3::DVec3::try_normalize

*Function*

Returns `self` normalized to length 1.0 if possible, else returns `None`.

In particular, if the input is zero (or very close to zero), or non-finite,
the result of this operation will be `None`.

See also [`Self::normalize_or_zero()`].

```rust
fn try_normalize(self: Self) -> Option<Self>
```



