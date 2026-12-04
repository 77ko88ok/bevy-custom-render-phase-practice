**glam > dcamera > rh > view**

# Module: dcamera::rh::view

## Contents

**Functions**

- [`look_at_affine3`](#look_at_affine3) - Returns an `DAffine3` view transform from eye, focal point, and up.
- [`look_at_mat3`](#look_at_mat3) - Returns a `DMat3` view rotation (no translation) from eye, focal point, and up.
- [`look_at_mat4`](#look_at_mat4) - Returns a `DMat4` view matrix from eye, focal point, and up.
- [`look_at_quat`](#look_at_quat) - Returns a `DQuat` view rotation from eye, focal point, and up.
- [`look_to_affine3`](#look_to_affine3) - Returns an `DAffine3` view transform from eye, forward direction, and up.
- [`look_to_mat3`](#look_to_mat3) - Returns a `DMat3` view rotation (no translation) from direction and up.
- [`look_to_mat4`](#look_to_mat4) - Returns a `DMat4` view matrix from eye, forward direction, and up.
- [`look_to_quat`](#look_to_quat) - Returns a `DQuat` view rotation from direction and up.

---

## glam::dcamera::rh::view::look_at_affine3

*Function*

Returns an `DAffine3` view transform from eye, focal point, and up.

Transforms right-handed world space points into right-handed Y-up view space.

# Panics

Will panic if `up` is not normalized, if `center` is equal to `eye`, or if the view
direction is parallel to `up`, when `glam_assert` is enabled.

```rust
fn look_at_affine3(eye: crate::DVec3, center: crate::DVec3, up: crate::DVec3) -> crate::DAffine3
```



## glam::dcamera::rh::view::look_at_mat3

*Function*

Returns a `DMat3` view rotation (no translation) from eye, focal point, and up.

Transforms right-handed world space points into right-handed Y-up view space.

# Panics

Will panic if `up` is not normalized, if `center` is equal to `eye`, or if the view
direction is parallel to `up`, when `glam_assert` is enabled.

```rust
fn look_at_mat3(eye: crate::DVec3, center: crate::DVec3, up: crate::DVec3) -> crate::DMat3
```



## glam::dcamera::rh::view::look_at_mat4

*Function*

Returns a `DMat4` view matrix from eye, focal point, and up.

Transforms right-handed world space points into right-handed Y-up view space.

# Panics

Will panic if `up` is not normalized, if `center` is equal to `eye`, or if the view
direction is parallel to `up`, when `glam_assert` is enabled.

```rust
fn look_at_mat4(eye: crate::DVec3, center: crate::DVec3, up: crate::DVec3) -> crate::DMat4
```



## glam::dcamera::rh::view::look_at_quat

*Function*

Returns a `DQuat` view rotation from eye, focal point, and up.

Transforms right-handed world space points into right-handed Y-up view space.

# Panics

Will panic if `up` is not normalized, if `center` is equal to `eye`, or if the view
direction is parallel to `up`, when `glam_assert` is enabled.

```rust
fn look_at_quat(eye: crate::DVec3, center: crate::DVec3, up: crate::DVec3) -> crate::DQuat
```



## glam::dcamera::rh::view::look_to_affine3

*Function*

Returns an `DAffine3` view transform from eye, forward direction, and up.

Transforms right-handed world space points into right-handed Y-up view space.

# Panics

Will panic if `dir` or `up` are not normalized, or if `dir` and `up` are parallel,
when `glam_assert` is enabled.

```rust
fn look_to_affine3(eye: crate::DVec3, dir: crate::DVec3, up: crate::DVec3) -> crate::DAffine3
```



## glam::dcamera::rh::view::look_to_mat3

*Function*

Returns a `DMat3` view rotation (no translation) from direction and up.

Transforms right-handed world space points into right-handed Y-up view space.

# Panics

Will panic if `dir` or `up` are not normalized, or if `dir` and `up` are parallel,
when `glam_assert` is enabled.

```rust
fn look_to_mat3(dir: crate::DVec3, up: crate::DVec3) -> crate::DMat3
```



## glam::dcamera::rh::view::look_to_mat4

*Function*

Returns a `DMat4` view matrix from eye, forward direction, and up.

Transforms right-handed world space points into right-handed Y-up view space.

# Panics

Will panic if `dir` or `up` are not normalized, or if `dir` and `up` are parallel,
when `glam_assert` is enabled.

```rust
fn look_to_mat4(eye: crate::DVec3, dir: crate::DVec3, up: crate::DVec3) -> crate::DMat4
```



## glam::dcamera::rh::view::look_to_quat

*Function*

Returns a `DQuat` view rotation from direction and up.

Transforms right-handed world space points into right-handed Y-up view space.

# Panics

Will panic if `dir` or `up` are not normalized, or if `dir` and `up` are parallel,
when `glam_assert` is enabled.

```rust
fn look_to_quat(dir: crate::DVec3, up: crate::DVec3) -> crate::DQuat
```



