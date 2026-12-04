**glam > f32 > sse2 > mat4 > Mat4**

# Module: f32::sse2::mat4::Mat4

## Contents

**Functions**

- [`col_mut`](#col_mut) - Returns a mutable reference to the matrix column for the given `index`.
- [`from_cols`](#from_cols) - Creates a 4x4 matrix from four column vectors.
- [`from_cols_array`](#from_cols_array) - Creates a 4x4 matrix from a `[f32; 16]` array stored in column major order.
- [`from_cols_slice`](#from_cols_slice) - Creates a 4x4 matrix from the first 16 values in `slice`.
- [`from_quat`](#from_quat) - Creates an affine transformation matrix from the given `rotation` quaternion.
- [`from_rows`](#from_rows) - Creates a 4x4 matrix from four row vectors.
- [`from_rows_array`](#from_rows_array) - Creates a 4x4 matrix from a `[f32; 16]` array stored in row major order.
- [`from_rows_slice`](#from_rows_slice) - Creates a 4x4 matrix from the first 16 values in `slice`, stored in row
- [`from_scale`](#from_scale) - Creates an affine transformation matrix containing the given 3D non-uniform `scale`.
- [`from_scale_rotation_translation`](#from_scale_rotation_translation) - Creates an affine transformation matrix from the given 3D `scale`, `rotation` and
- [`from_translation`](#from_translation) - Creates an affine transformation matrix from the given 3D `translation`.
- [`inverse_or_zero`](#inverse_or_zero) - Returns the inverse of `self` or `Mat4::ZERO` if the matrix is not
- [`project_point3`](#project_point3) - Transforms the given 3D vector as a point, applying perspective correction.
- [`project_point3a`](#project_point3a) - Transforms the given [`Vec3A`] as a 3D point, applying perspective correction.
- [`row`](#row) - Returns the matrix row for the given `index`.
- [`set_row`](#set_row) - Sets the matrix row for the given `index`.
- [`to_cols_array`](#to_cols_array) - Creates a `[f32; 16]` array storing data in column major order.
- [`to_rows_array`](#to_rows_array) - Creates a `[f32; 16]` array storing data in row major order.
- [`transform_point3`](#transform_point3) - Transforms the given 3D vector as a point.
- [`transform_vector3`](#transform_vector3) - Transforms the given 3D vector as a direction.
- [`try_inverse`](#try_inverse) - Returns the inverse of `self` or `None` if the matrix is not invertible, or if

---

## glam::f32::sse2::mat4::Mat4::col_mut

*Function*

Returns a mutable reference to the matrix column for the given `index`.

# Panics

Panics if `index` is greater than 3.

```rust
fn col_mut(self: & mut Self, index: usize) -> & mut Vec4
```



## glam::f32::sse2::mat4::Mat4::from_cols

*Function*

Creates a 4x4 matrix from four column vectors.

See also [`Self::from_rows`] when the data is in row major order.

```rust
fn from_cols(x_axis: Vec4, y_axis: Vec4, z_axis: Vec4, w_axis: Vec4) -> Self
```



## glam::f32::sse2::mat4::Mat4::from_cols_array

*Function*

Creates a 4x4 matrix from a `[f32; 16]` array stored in column major order.

If the data is in row major order use [`Self::from_rows_array`] instead.

```rust
fn from_cols_array(m: &[f32; 16]) -> Self
```



## glam::f32::sse2::mat4::Mat4::from_cols_slice

*Function*

Creates a 4x4 matrix from the first 16 values in `slice`.

See also [`Self::from_rows_slice`] when the slice is in row major order.

# Panics

Panics if `slice` is less than 16 elements long.

```rust
fn from_cols_slice(slice: &[f32]) -> Self
```



## glam::f32::sse2::mat4::Mat4::from_quat

*Function*

Creates an affine transformation matrix from the given `rotation` quaternion.

The resulting matrix can be used to transform 3D points and vectors. See
[`Self::transform_point3()`] and [`Self::transform_vector3()`].

# Panics

Will panic if `rotation` is not normalized when `glam_assert` is enabled.

```rust
fn from_quat(rotation: Quat) -> Self
```



## glam::f32::sse2::mat4::Mat4::from_rows

*Function*

Creates a 4x4 matrix from four row vectors.

Matrices are stored in column major order, so the given rows are permuted into
the matrix layout. Use [`Self::from_cols`] instead when the data is already in
column major order.

```rust
fn from_rows(row0: Vec4, row1: Vec4, row2: Vec4, row3: Vec4) -> Self
```



## glam::f32::sse2::mat4::Mat4::from_rows_array

*Function*

Creates a 4x4 matrix from a `[f32; 16]` array stored in row major order.

Matrices are stored in column major order, so the array is permuted into the
matrix layout. Use [`Self::from_cols_array`] instead when the data is already in
column major order.

```rust
fn from_rows_array(m: &[f32; 16]) -> Self
```



## glam::f32::sse2::mat4::Mat4::from_rows_slice

*Function*

Creates a 4x4 matrix from the first 16 values in `slice`, stored in row
major order.

Matrices are stored in column major order, so the slice is permuted into the
matrix layout. Use [`Self::from_cols_slice`] instead when the slice is already in
column major order.

# Panics

Panics if `slice` is less than 16 elements long.

```rust
fn from_rows_slice(slice: &[f32]) -> Self
```



## glam::f32::sse2::mat4::Mat4::from_scale

*Function*

Creates an affine transformation matrix containing the given 3D non-uniform `scale`.

The resulting matrix can be used to transform 3D points and vectors. See
[`Self::transform_point3()`] and [`Self::transform_vector3()`].

# Panics

Will panic if all elements of `scale` are zero when `glam_assert` is enabled.

```rust
fn from_scale(scale: Vec3) -> Self
```



## glam::f32::sse2::mat4::Mat4::from_scale_rotation_translation

*Function*

Creates an affine transformation matrix from the given 3D `scale`, `rotation` and
`translation`.

The resulting matrix can be used to transform 3D points and vectors. See
[`Self::transform_point3()`] and [`Self::transform_vector3()`].

# Panics

Will panic if `rotation` is not normalized when `glam_assert` is enabled.

```rust
fn from_scale_rotation_translation(scale: Vec3, rotation: Quat, translation: Vec3) -> Self
```



## glam::f32::sse2::mat4::Mat4::from_translation

*Function*

Creates an affine transformation matrix from the given 3D `translation`.

The resulting matrix can be used to transform 3D points and vectors. See
[`Self::transform_point3()`] and [`Self::transform_vector3()`].

```rust
fn from_translation(translation: Vec3) -> Self
```



## glam::f32::sse2::mat4::Mat4::inverse_or_zero

*Function*

Returns the inverse of `self` or `Mat4::ZERO` if the matrix is not
invertible, or if the inverse is not finite.

```rust
fn inverse_or_zero(self: &Self) -> Self
```



## glam::f32::sse2::mat4::Mat4::project_point3

*Function*

Transforms the given 3D vector as a point, applying perspective correction.

This is the equivalent of multiplying the 3D vector as a 4D vector where `w` is `1.0`.
The perspective divide is performed meaning the resulting 3D vector is divided by `w`.

This method assumes that `self` contains a projective transform.

```rust
fn project_point3(self: &Self, rhs: Vec3) -> Vec3
```



## glam::f32::sse2::mat4::Mat4::project_point3a

*Function*

Transforms the given [`Vec3A`] as a 3D point, applying perspective correction.

This is the equivalent of multiplying the [`Vec3A`] as a 4D vector where `w` is `1.0`.
The perspective divide is performed meaning the resulting 3D vector is divided by `w`.

This method assumes that `self` contains a projective transform.

```rust
fn project_point3a(self: &Self, rhs: Vec3A) -> Vec3A
```



## glam::f32::sse2::mat4::Mat4::row

*Function*

Returns the matrix row for the given `index`.

See also [`Self::set_row`] when you need to change the row.

# Panics

Panics if `index` is greater than 3.

```rust
fn row(self: &Self, index: usize) -> Vec4
```



## glam::f32::sse2::mat4::Mat4::set_row

*Function*

Sets the matrix row for the given `index`.

Matrices are stored in column major order, so the row is spread across all
4 columns and writing it touches every column. Use [`Self::col_mut`]
instead when you can work with columns. See also [`Self::row`].

# Panics

Panics if `index` is greater than 3.

```rust
fn set_row(self: & mut Self, index: usize, row: Vec4)
```



## glam::f32::sse2::mat4::Mat4::to_cols_array

*Function*

Creates a `[f32; 16]` array storing data in column major order.

If you require the data in row major order use [`Self::to_rows_array`] instead.

```rust
fn to_cols_array(self: &Self) -> [f32; 16]
```



## glam::f32::sse2::mat4::Mat4::to_rows_array

*Function*

Creates a `[f32; 16]` array storing data in row major order.

Matrices are stored in column major order, so the array is permuted out of the
column major storage. Use [`Self::to_cols_array`] instead when you want data in
column major order.

```rust
fn to_rows_array(self: &Self) -> [f32; 16]
```



## glam::f32::sse2::mat4::Mat4::transform_point3

*Function*

Transforms the given 3D vector as a point.

This is the equivalent of multiplying the 3D vector as a 4D vector where `w` is
`1.0`.

This method assumes that `self` contains a valid affine transform. It does not perform
a perspective divide, if `self` contains a perspective transform, or if you are unsure,
the [`Self::project_point3()`] method should be used instead.

# Panics

Will panic if the 3rd row of `self` is not `(0, 0, 0, 1)` when `glam_assert` is enabled.

```rust
fn transform_point3(self: &Self, rhs: Vec3) -> Vec3
```



## glam::f32::sse2::mat4::Mat4::transform_vector3

*Function*

Transforms the given 3D vector as a direction.

This is the equivalent of multiplying the 3D vector as a 4D vector where `w` is
`0.0`.

This method assumes that `self` contains a valid affine transform.

# Panics

Will panic if the 3rd row of `self` is not `(0, 0, 0, 1)` when `glam_assert` is enabled.

```rust
fn transform_vector3(self: &Self, rhs: Vec3) -> Vec3
```



## glam::f32::sse2::mat4::Mat4::try_inverse

*Function*

Returns the inverse of `self` or `None` if the matrix is not invertible, or if
the inverse is not finite.

```rust
fn try_inverse(self: &Self) -> Option<Self>
```



