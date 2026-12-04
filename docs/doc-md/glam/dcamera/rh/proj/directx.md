**glam > dcamera > rh > proj > directx**

# Module: dcamera::rh::proj::directx

## Contents

**Functions**

- [`frustum`](#frustum) - Creates a perspective projection from a frustum for use with DirectX and WebGPU.
- [`orthographic`](#orthographic) - Creates an orthographic projection matrix for use with DirectX and WebGPU.
- [`perspective`](#perspective) - Creates a perspective projection matrix for use with DirectX and WebGPU.
- [`perspective_infinite`](#perspective_infinite) - Creates an infinite perspective projection matrix for use with DirectX and WebGPU.
- [`perspective_infinite_reverse`](#perspective_infinite_reverse) - Creates an infinite perspective projection matrix with reversed depth for use with

---

## glam::dcamera::rh::proj::directx::frustum

*Function*

Creates a perspective projection from a frustum for use with DirectX and WebGPU.

Expects a right-handed Y-up view space input.
Outputs NDC with Z in [0, 1] and Y-up.

# Panics

Will panic if `left` is equal to `right`, if `bottom` is equal to
`top`, or if `near` or `far` are less than or equal to zero, or if `near` is
equal to `far`, when `glam_assert` is enabled.

```rust
fn frustum(left: f64, right: f64, bottom: f64, top: f64, near: f64, far: f64) -> crate::DMat4
```



## glam::dcamera::rh::proj::directx::orthographic

*Function*

Creates an orthographic projection matrix for use with DirectX and WebGPU.

Expects a right-handed Y-up view space input.
Outputs NDC with Z in [0, 1] and Y-up.

# Panics

Will panic if `left` is equal to `right`, if `bottom` is equal to
`top`, or if `near` is equal to `far` when `glam_assert` is enabled.

```rust
fn orthographic(left: f64, right: f64, bottom: f64, top: f64, near: f64, far: f64) -> crate::DMat4
```



## glam::dcamera::rh::proj::directx::perspective

*Function*

Creates a perspective projection matrix for use with DirectX and WebGPU.

Expects a right-handed Y-up view space input.
Outputs NDC with Z in [0, 1] and Y-up.

# Panics

Will panic if `vertical_fov` is not in the range `(0, π)`, if `aspect_ratio` is
zero, or if `near` or `far` are less than or equal to zero, or if `near` is equal to
`far`, when `glam_assert` is enabled.

```rust
fn perspective(vertical_fov: f64, aspect_ratio: f64, near: f64, far: f64) -> crate::DMat4
```



## glam::dcamera::rh::proj::directx::perspective_infinite

*Function*

Creates an infinite perspective projection matrix for use with DirectX and WebGPU.

Like `perspective`, but with an infinite value for `far`. Points at distance
`near` map to depth `0`; as distance approaches infinity, depth approaches `1`.

Expects a right-handed Y-up view space input.
Outputs NDC with Z in [0, 1] and Y-up.

# Panics

Will panic if `vertical_fov` is not in the range `(0, π)`, if `aspect_ratio` is
zero, or if `near` is less than or equal to zero when `glam_assert` is enabled.

```rust
fn perspective_infinite(vertical_fov: f64, aspect_ratio: f64, near: f64) -> crate::DMat4
```



## glam::dcamera::rh::proj::directx::perspective_infinite_reverse

*Function*

Creates an infinite perspective projection matrix with reversed depth for use with
DirectX and WebGPU.

Maps `near` to depth `1` and infinity to depth `0`.

Reversed Z improves depth precision when used with a floating-point depth buffer.

Expects a right-handed Y-up view space input.
Outputs NDC with Z in [0, 1] and Y-up.

# Panics

Will panic if `vertical_fov` is not in the range `(0, π)`, if `aspect_ratio` is
zero, or if `near` is less than or equal to zero when `glam_assert` is enabled.

```rust
fn perspective_infinite_reverse(vertical_fov: f64, aspect_ratio: f64, near: f64) -> crate::DMat4
```



