**glam > camera > rh > view**

# Module: camera::rh::view

## Contents

**Functions**

- [`look_at_affine3`](#look_at_affine3) - Returns an `Affine3` view transform from eye, focal point, and up.
- [`look_at_affine3a`](#look_at_affine3a) - Returns an `Affine3A` view transform from eye, focal point, and up.
- [`look_at_mat3`](#look_at_mat3) - Returns a `Mat3` view rotation (no translation) from eye, focal point, and up.
- [`look_at_mat3a`](#look_at_mat3a) - Returns a `Mat3A` view rotation (no translation) from eye, focal point, and up.
- [`look_at_mat4`](#look_at_mat4) - Returns a `Mat4` view matrix from eye, focal point, and up.
- [`look_at_quat`](#look_at_quat) - Returns a `Quat` view rotation from eye, focal point, and up.
- [`look_to_affine3`](#look_to_affine3) - Returns an `Affine3` view transform from eye, forward direction, and up.
- [`look_to_affine3a`](#look_to_affine3a) - Returns an `Affine3A` view transform from eye, forward direction, and up.
- [`look_to_mat3`](#look_to_mat3) - Returns a `Mat3` view rotation (no translation) from direction and up.
- [`look_to_mat3a`](#look_to_mat3a) - Returns a `Mat3A` view rotation (no translation) from direction and up.
- [`look_to_mat4`](#look_to_mat4) - Returns a `Mat4` view matrix from eye, forward direction, and up.
- [`look_to_quat`](#look_to_quat) - Returns a `Quat` view rotation from direction and up.

---

## glam::camera::rh::view::look_at_affine3

*Function*

Returns an `Affine3` view transform from eye, focal point, and up.

Transforms right-handed world space points into right-handed Y-up view space.

# Panics

Will panic if `up` is not normalized, if `center` is equal to `eye`, or if the view
direction is parallel to `up`, when `glam_assert` is enabled.

```rust
fn look_at_affine3(eye: crate::Vec3, center: crate::Vec3, up: crate::Vec3) -> crate::Affine3
```



## glam::camera::rh::view::look_at_affine3a

*Function*

Returns an `Affine3A` view transform from eye, focal point, and up.

Transforms right-handed world space points into right-handed Y-up view space.

# Panics

Will panic if `up` is not normalized, if `center` is equal to `eye`, or if the view
direction is parallel to `up`, when `glam_assert` is enabled.

```rust
fn look_at_affine3a(eye: crate::Vec3, center: crate::Vec3, up: crate::Vec3) -> crate::Affine3A
```



## glam::camera::rh::view::look_at_mat3

*Function*

Returns a `Mat3` view rotation (no translation) from eye, focal point, and up.

Transforms right-handed world space points into right-handed Y-up view space.

# Panics

Will panic if `up` is not normalized, if `center` is equal to `eye`, or if the view
direction is parallel to `up`, when `glam_assert` is enabled.

```rust
fn look_at_mat3(eye: crate::Vec3, center: crate::Vec3, up: crate::Vec3) -> crate::Mat3
```



## glam::camera::rh::view::look_at_mat3a

*Function*

Returns a `Mat3A` view rotation (no translation) from eye, focal point, and up.

Transforms right-handed world space points into right-handed Y-up view space.

# Panics

Will panic if `up` is not normalized, if `center` is equal to `eye`, or if the view
direction is parallel to `up`, when `glam_assert` is enabled.

```rust
fn look_at_mat3a(eye: crate::Vec3, center: crate::Vec3, up: crate::Vec3) -> crate::Mat3A
```



## glam::camera::rh::view::look_at_mat4

*Function*

Returns a `Mat4` view matrix from eye, focal point, and up.

Transforms right-handed world space points into right-handed Y-up view space.

# Panics

Will panic if `up` is not normalized, if `center` is equal to `eye`, or if the view
direction is parallel to `up`, when `glam_assert` is enabled.

```rust
fn look_at_mat4(eye: crate::Vec3, center: crate::Vec3, up: crate::Vec3) -> crate::Mat4
```



## glam::camera::rh::view::look_at_quat

*Function*

Returns a `Quat` view rotation from eye, focal point, and up.

Transforms right-handed world space points into right-handed Y-up view space.

# Panics

Will panic if `up` is not normalized, if `center` is equal to `eye`, or if the view
direction is parallel to `up`, when `glam_assert` is enabled.

```rust
fn look_at_quat(eye: crate::Vec3, center: crate::Vec3, up: crate::Vec3) -> crate::Quat
```



## glam::camera::rh::view::look_to_affine3

*Function*

Returns an `Affine3` view transform from eye, forward direction, and up.

Transforms right-handed world space points into right-handed Y-up view space.

# Panics

Will panic if `dir` or `up` are not normalized, or if `dir` and `up` are parallel,
when `glam_assert` is enabled.

```rust
fn look_to_affine3(eye: crate::Vec3, dir: crate::Vec3, up: crate::Vec3) -> crate::Affine3
```



## glam::camera::rh::view::look_to_affine3a

*Function*

Returns an `Affine3A` view transform from eye, forward direction, and up.

Transforms right-handed world space points into right-handed Y-up view space.

# Panics

Will panic if `dir` or `up` are not normalized, or if `dir` and `up` are parallel,
when `glam_assert` is enabled.

```rust
fn look_to_affine3a(eye: crate::Vec3, dir: crate::Vec3, up: crate::Vec3) -> crate::Affine3A
```



## glam::camera::rh::view::look_to_mat3

*Function*

Returns a `Mat3` view rotation (no translation) from direction and up.

Transforms right-handed world space points into right-handed Y-up view space.

# Panics

Will panic if `dir` or `up` are not normalized, or if `dir` and `up` are parallel,
when `glam_assert` is enabled.

```rust
fn look_to_mat3(dir: crate::Vec3, up: crate::Vec3) -> crate::Mat3
```



## glam::camera::rh::view::look_to_mat3a

*Function*

Returns a `Mat3A` view rotation (no translation) from direction and up.

Transforms right-handed world space points into right-handed Y-up view space.

# Panics

Will panic if `dir` or `up` are not normalized, or if `dir` and `up` are parallel,
when `glam_assert` is enabled.

```rust
fn look_to_mat3a(dir: crate::Vec3, up: crate::Vec3) -> crate::Mat3A
```



## glam::camera::rh::view::look_to_mat4

*Function*

Returns a `Mat4` view matrix from eye, forward direction, and up.

Transforms right-handed world space points into right-handed Y-up view space.

# Panics

Will panic if `dir` or `up` are not normalized, or if `dir` and `up` are parallel,
when `glam_assert` is enabled.

```rust
fn look_to_mat4(eye: crate::Vec3, dir: crate::Vec3, up: crate::Vec3) -> crate::Mat4
```



## glam::camera::rh::view::look_to_quat

*Function*

Returns a `Quat` view rotation from direction and up.

Transforms right-handed world space points into right-handed Y-up view space.

# Panics

Will panic if `dir` or `up` are not normalized, or if `dir` and `up` are parallel,
when `glam_assert` is enabled.

```rust
fn look_to_quat(dir: crate::Vec3, up: crate::Vec3) -> crate::Quat
```



