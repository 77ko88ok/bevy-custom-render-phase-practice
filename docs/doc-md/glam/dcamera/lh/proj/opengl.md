**glam > dcamera > lh > proj > opengl**

# Module: dcamera::lh::proj::opengl

## Contents

**Functions**

- [`frustum`](#frustum) - Creates a perspective projection matrix from a frustum for use with OpenGL.
- [`orthographic`](#orthographic) - Creates an orthographic projection matrix for use with OpenGL.
- [`perspective`](#perspective) - Creates a perspective projection matrix for use with OpenGL.

---

## glam::dcamera::lh::proj::opengl::frustum

*Function*

Creates a perspective projection matrix from a frustum for use with OpenGL.

Expects a left-handed Y-up view space input.
Outputs NDC with Z in [-1, 1] and Y-up.

# Panics

Will panic if `left` is equal to `right`, if `bottom` is equal to
`top`, or if `near` or `far` are less than or equal to zero, or if `near` is
equal to `far`, when `glam_assert` is enabled.

```rust
fn frustum(left: f64, right: f64, bottom: f64, top: f64, near: f64, far: f64) -> crate::DMat4
```



## glam::dcamera::lh::proj::opengl::orthographic

*Function*

Creates an orthographic projection matrix for use with OpenGL.

Expects a left-handed Y-up view space input.
Outputs NDC with Z in [-1, 1] and Y-up.

# Panics

Will panic if `left` is equal to `right`, if `bottom` is equal to
`top`, or if `near` is equal to `far` when `glam_assert` is enabled.

```rust
fn orthographic(left: f64, right: f64, bottom: f64, top: f64, near: f64, far: f64) -> crate::DMat4
```



## glam::dcamera::lh::proj::opengl::perspective

*Function*

Creates a perspective projection matrix for use with OpenGL.

Expects a left-handed Y-up view space input.
Outputs NDC with Z in [-1, 1] and Y-up.

# Panics

Will panic if `vertical_fov` is not in the range `(0, π)`, if `aspect_ratio` is
zero, or if `near` or `far` are less than or equal to zero, or if `near` is equal to
`far`, when `glam_assert` is enabled.

```rust
fn perspective(vertical_fov: f64, aspect_ratio: f64, near: f64, far: f64) -> crate::DMat4
```



