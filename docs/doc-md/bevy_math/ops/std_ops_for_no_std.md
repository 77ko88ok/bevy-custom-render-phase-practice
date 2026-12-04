**bevy_math > ops > std_ops_for_no_std**

# Module: ops::std_ops_for_no_std

## Contents

**Functions**

- [`abs`](#abs) - Computes the absolute value of x.
- [`ceil`](#ceil) - Returns the smallest integer greater than or equal to `x`.
- [`copysign`](#copysign) - Returns a number composed of the magnitude of `x` and the sign of `y`.
- [`floor`](#floor) - Returns the largest integer less than or equal to `x`.
- [`fract`](#fract) - Returns the fractional part of `x`.
- [`rem_euclid`](#rem_euclid) - Calculates the least nonnegative remainder of `x (mod y)`.
- [`round`](#round) - Returns the nearest integer to `x`. If a value is half-way between two integers, round away from `0.0`.
- [`sqrt`](#sqrt) - Returns the square root of a number.

---

## bevy_math::ops::std_ops_for_no_std::abs

*Function*

Computes the absolute value of x.

This function always returns the precise result.

```rust
fn abs(x: f32) -> f32
```



## bevy_math::ops::std_ops_for_no_std::ceil

*Function*

Returns the smallest integer greater than or equal to `x`.

This function always returns the precise result.

```rust
fn ceil(x: f32) -> f32
```



## bevy_math::ops::std_ops_for_no_std::copysign

*Function*

Returns a number composed of the magnitude of `x` and the sign of `y`.

Equal to `x` if the sign of `x` and `y` are the same, otherwise equal to `-x`. If `x` is a
`NaN`, then a `NaN` with the sign bit of `y` is returned. Note, however, that conserving the
sign bit on `NaN` across arithmetical operations is not generally guaranteed.

```rust
fn copysign(x: f32, y: f32) -> f32
```



## bevy_math::ops::std_ops_for_no_std::floor

*Function*

Returns the largest integer less than or equal to `x`.

This function always returns the precise result.

```rust
fn floor(x: f32) -> f32
```



## bevy_math::ops::std_ops_for_no_std::fract

*Function*

Returns the fractional part of `x`.

This function always returns the precise result.

```rust
fn fract(x: f32) -> f32
```



## bevy_math::ops::std_ops_for_no_std::rem_euclid

*Function*

Calculates the least nonnegative remainder of `x (mod y)`.

The result of this operation is guaranteed to be the rounded infinite-precision result.

```rust
fn rem_euclid(x: f32, y: f32) -> f32
```



## bevy_math::ops::std_ops_for_no_std::round

*Function*

Returns the nearest integer to `x`. If a value is half-way between two integers, round away from `0.0`.

This function always returns the precise result.

```rust
fn round(x: f32) -> f32
```



## bevy_math::ops::std_ops_for_no_std::sqrt

*Function*

Returns the square root of a number.

The result of this operation is guaranteed to be the rounded infinite-precision result.
It is specified by IEEE 754 as `squareRoot` and guaranteed not to change.

```rust
fn sqrt(x: f32) -> f32
```



