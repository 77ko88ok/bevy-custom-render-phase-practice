**bevy_math > ops > std_ops**

# Module: ops::std_ops

## Contents

**Functions**

- [`acos`](#acos) - Computes the arccosine of a number. Return value is in radians in
- [`acosh`](#acosh) - Inverse hyperbolic cosine function.
- [`asin`](#asin) - Computes the arcsine of a number. Return value is in radians in
- [`asinh`](#asinh) - Inverse hyperbolic sine function.
- [`atan`](#atan) - Computes the arctangent of a number. Return value is in radians in the
- [`atan2`](#atan2) - Computes the four-quadrant arctangent of `y` and `x` in radians.
- [`atanh`](#atanh) - Inverse hyperbolic tangent function.
- [`cbrt`](#cbrt) - Returns the cube root of a number.
- [`cos`](#cos) - Computes the cosine of a number (in radians).
- [`cosh`](#cosh) - Hyperbolic cosine function.
- [`exp`](#exp) - Returns `e^(self)`, (the exponential function).
- [`exp2`](#exp2) - Returns `2^(self)`.
- [`exp_m1`](#exp_m1) - Returns `e^(self) - 1` in a way that is accurate even if the
- [`hypot`](#hypot) - Compute the distance between the origin and a point `(x, y)` on the Euclidean plane.
- [`ln`](#ln) - Returns the natural logarithm of the number.
- [`ln_1p`](#ln_1p) - Returns `ln(1+n)` (natural logarithm) more accurately than if
- [`log10`](#log10) - Returns the base 10 logarithm of the number.
- [`log2`](#log2) - Returns the base 2 logarithm of the number.
- [`powf`](#powf) - Raises a number to a floating point power.
- [`sin`](#sin) - Computes the sine of a number (in radians).
- [`sin_cos`](#sin_cos) - Simultaneously computes the sine and cosine of the number, `x`. Returns
- [`sinh`](#sinh) - Hyperbolic sine function.
- [`tan`](#tan) - Computes the tangent of a number (in radians).
- [`tanh`](#tanh) - Hyperbolic tangent function.

---

## bevy_math::ops::std_ops::acos

*Function*

Computes the arccosine of a number. Return value is in radians in
the range [0, pi] or NaN if the number is outside the range
[-1, 1].

Precision is specified when the `libm` feature is enabled.

```rust
fn acos(x: f32) -> f32
```



## bevy_math::ops::std_ops::acosh

*Function*

Inverse hyperbolic cosine function.

Precision is specified when the `libm` feature is enabled.

```rust
fn acosh(x: f32) -> f32
```



## bevy_math::ops::std_ops::asin

*Function*

Computes the arcsine of a number. Return value is in radians in
the range [-pi/2, pi/2] or NaN if the number is outside the range
[-1, 1].

Precision is specified when the `libm` feature is enabled.

```rust
fn asin(x: f32) -> f32
```



## bevy_math::ops::std_ops::asinh

*Function*

Inverse hyperbolic sine function.

Precision is specified when the `libm` feature is enabled.

```rust
fn asinh(x: f32) -> f32
```



## bevy_math::ops::std_ops::atan

*Function*

Computes the arctangent of a number. Return value is in radians in the
range [-pi/2, pi/2];

Precision is specified when the `libm` feature is enabled.

```rust
fn atan(x: f32) -> f32
```



## bevy_math::ops::std_ops::atan2

*Function*

Computes the four-quadrant arctangent of `y` and `x` in radians.

* `x = 0`, `y = 0`: `0`
* `x >= 0`: `arctan(y/x)` -> `[-pi/2, pi/2]`
* `y >= 0`: `arctan(y/x) + pi` -> `(pi/2, pi]`
* `y < 0`: `arctan(y/x) - pi` -> `(-pi, -pi/2)`

Precision is specified when the `libm` feature is enabled.

```rust
fn atan2(y: f32, x: f32) -> f32
```



## bevy_math::ops::std_ops::atanh

*Function*

Inverse hyperbolic tangent function.

Precision is specified when the `libm` feature is enabled.

```rust
fn atanh(x: f32) -> f32
```



## bevy_math::ops::std_ops::cbrt

*Function*

Returns the cube root of a number.

Precision is specified when the `libm` feature is enabled.

```rust
fn cbrt(x: f32) -> f32
```



## bevy_math::ops::std_ops::cos

*Function*

Computes the cosine of a number (in radians).

Precision is specified when the `libm` feature is enabled.

```rust
fn cos(x: f32) -> f32
```



## bevy_math::ops::std_ops::cosh

*Function*

Hyperbolic cosine function.

Precision is specified when the `libm` feature is enabled.

```rust
fn cosh(x: f32) -> f32
```



## bevy_math::ops::std_ops::exp

*Function*

Returns `e^(self)`, (the exponential function).

Precision is specified when the `libm` feature is enabled.

```rust
fn exp(x: f32) -> f32
```



## bevy_math::ops::std_ops::exp2

*Function*

Returns `2^(self)`.

Precision is specified when the `libm` feature is enabled.

```rust
fn exp2(x: f32) -> f32
```



## bevy_math::ops::std_ops::exp_m1

*Function*

Returns `e^(self) - 1` in a way that is accurate even if the
number is close to zero.

Precision is specified when the `libm` feature is enabled.

```rust
fn exp_m1(x: f32) -> f32
```



## bevy_math::ops::std_ops::hypot

*Function*

Compute the distance between the origin and a point `(x, y)` on the Euclidean plane.
Equivalently, compute the length of the hypotenuse of a right-angle triangle with other sides having length `x.abs()` and `y.abs()`.

Precision is specified when the `libm` feature is enabled.

```rust
fn hypot(x: f32, y: f32) -> f32
```



## bevy_math::ops::std_ops::ln

*Function*

Returns the natural logarithm of the number.

Precision is specified when the `libm` feature is enabled.

```rust
fn ln(x: f32) -> f32
```



## bevy_math::ops::std_ops::ln_1p

*Function*

Returns `ln(1+n)` (natural logarithm) more accurately than if
the operations were performed separately.

Precision is specified when the `libm` feature is enabled.

```rust
fn ln_1p(x: f32) -> f32
```



## bevy_math::ops::std_ops::log10

*Function*

Returns the base 10 logarithm of the number.

Precision is specified when the `libm` feature is enabled.

```rust
fn log10(x: f32) -> f32
```



## bevy_math::ops::std_ops::log2

*Function*

Returns the base 2 logarithm of the number.

Precision is specified when the `libm` feature is enabled.

```rust
fn log2(x: f32) -> f32
```



## bevy_math::ops::std_ops::powf

*Function*

Raises a number to a floating point power.

Precision is specified when the `libm` feature is enabled.

```rust
fn powf(x: f32, y: f32) -> f32
```



## bevy_math::ops::std_ops::sin

*Function*

Computes the sine of a number (in radians).

Precision is specified when the `libm` feature is enabled.

```rust
fn sin(x: f32) -> f32
```



## bevy_math::ops::std_ops::sin_cos

*Function*

Simultaneously computes the sine and cosine of the number, `x`. Returns
`(sin(x), cos(x))`.

Precision is specified when the `libm` feature is enabled.

```rust
fn sin_cos(x: f32) -> (f32, f32)
```



## bevy_math::ops::std_ops::sinh

*Function*

Hyperbolic sine function.

Precision is specified when the `libm` feature is enabled.

```rust
fn sinh(x: f32) -> f32
```



## bevy_math::ops::std_ops::tan

*Function*

Computes the tangent of a number (in radians).

Precision is specified when the `libm` feature is enabled.

```rust
fn tan(x: f32) -> f32
```



## bevy_math::ops::std_ops::tanh

*Function*

Hyperbolic tangent function.

Precision is specified when the `libm` feature is enabled.

```rust
fn tanh(x: f32) -> f32
```



