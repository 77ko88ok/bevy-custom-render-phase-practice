**glam > camera > rh > proj > opengl**

# Module: camera::rh::proj::opengl

## Contents

**Functions**

- [`frustum`](#frustum) - Creates a perspective projection matrix from a frustum for use with OpenGL.
- [`orthographic`](#orthographic) - Creates an orthographic projection matrix for use with OpenGL.
- [`perspective`](#perspective) - Creates a perspective projection matrix for use with OpenGL.

---

## glam::camera::rh::proj::opengl::frustum

*Function*

Creates a perspective projection matrix from a frustum for use with OpenGL.

Expects a right-handed Y-up view space input.
Outputs NDC with Z in [-1, 1] and Y-up.

This is the OpenGL `glFrustum` equivalent.
See <https://registry.khronos.org/OpenGL-Refpages/gl2.1/xhtml/glFrustum.xml>

# Panics

Will panic if `left` is equal to `right`, if `bottom` is equal to
`top`, or if `near` or `far` are less than or equal to zero, or if `near` is
equal to `far`, when `glam_assert` is enabled.

```rust
fn frustum(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> crate::Mat4
```



## glam::camera::rh::proj::opengl::orthographic

*Function*

Creates an orthographic projection matrix for use with OpenGL.

Expects a right-handed Y-up view space input.
Outputs NDC with Z in [-1, 1] and Y-up.

This is the OpenGL `glOrtho` equivalent.

# Panics

Will panic if `left` is equal to `right`, if `bottom` is equal to
`top`, or if `near` is equal to `far` when `glam_assert` is enabled.

```rust
fn orthographic(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> crate::Mat4
```



## glam::camera::rh::proj::opengl::perspective

*Function*

Creates a perspective projection matrix for use with OpenGL.

Expects a right-handed Y-up view space input.
Outputs NDC with Z in [-1, 1] and Y-up.

This is the OpenGL `gluPerspective` equivalent.

# Panics

Will panic if `vertical_fov` is not in the range `(0, π)`, if `aspect_ratio` is
zero, or if `near` or `far` are less than or equal to zero, or if `near` is equal to
`far`, when `glam_assert` is enabled.

```rust
fn perspective(vertical_fov: f32, aspect_ratio: f32, near: f32, far: f32) -> crate::Mat4
```



