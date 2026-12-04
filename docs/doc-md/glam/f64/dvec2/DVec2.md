**glam > f64 > dvec2 > DVec2**

# Module: f64::dvec2::DVec2

## Contents

**Functions**

- [`from_angle`](#from_angle) - Creates a 2D vector containing `[angle.cos(), angle.sin()]`. This can be used in
- [`lerp`](#lerp) - Performs a linear interpolation between `self` and `rhs` based on the value `s`, using the
- [`lerp_monotonic`](#lerp_monotonic) - Performs a linear interpolation between `self` and `rhs` based on the value `s`, using the
- [`normalize_or_zero`](#normalize_or_zero) - Returns `self` normalized to length 1.0 if possible, else returns zero.
- [`rotate`](#rotate) - Returns `rhs` rotated by the angle of `self`. If `self` is normalized,
- [`rotate_angle`](#rotate_angle) - Rotates `self` by `angle` (in radians), equivalent to
- [`try_normalize`](#try_normalize) - Returns `self` normalized to length 1.0 if possible, else returns `None`.

---

## glam::f64::dvec2::DVec2::from_angle

*Function*

Creates a 2D vector containing `[angle.cos(), angle.sin()]`. This can be used in
conjunction with the [`rotate()`][Self::rotate()] method, e.g.
`DVec2::from_angle(PI).rotate(DVec2::Y)` will create the vector `[-1, 0]`
and rotate [`DVec2::Y`] around it returning `-DVec2::Y`.

```rust
fn from_angle(angle: f64) -> Self
```



## glam::f64::dvec2::DVec2::lerp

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



## glam::f64::dvec2::DVec2::lerp_monotonic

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



## glam::f64::dvec2::DVec2::normalize_or_zero

*Function*

Returns `self` normalized to length 1.0 if possible, else returns zero.

In particular, if the input is zero (or very close to zero), or non-finite,
the result of this operation will be zero.

See also [`Self::try_normalize()`].

```rust
fn normalize_or_zero(self: Self) -> Self
```



## glam::f64::dvec2::DVec2::rotate

*Function*

Returns `rhs` rotated by the angle of `self`. If `self` is normalized,
then this just rotation. This is what you usually want. Otherwise,
it will be like a rotation with a multiplication by `self`'s length.

This can be used in conjunction with the [`from_angle()`][Self::from_angle()] method, e.g.
`DVec2::from_angle(PI).rotate(DVec2::Y)` will create the vector `[-1, 0]`
and rotate [`DVec2::Y`] around it returning `-DVec2::Y`.

```rust
fn rotate(self: Self, rhs: Self) -> Self
```



## glam::f64::dvec2::DVec2::rotate_angle

*Function*

Rotates `self` by `angle` (in radians), equivalent to
`self.rotate(DVec2::from_angle(angle))`.

```rust
fn rotate_angle(self: Self, angle: f64) -> Self
```



## glam::f64::dvec2::DVec2::try_normalize

*Function*

Returns `self` normalized to length 1.0 if possible, else returns `None`.

In particular, if the input is zero (or very close to zero), or non-finite,
the result of this operation will be `None`.

See also [`Self::normalize_or_zero()`].

```rust
fn try_normalize(self: Self) -> Option<Self>
```



