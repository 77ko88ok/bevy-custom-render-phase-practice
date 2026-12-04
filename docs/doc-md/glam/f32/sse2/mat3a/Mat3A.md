**glam > f32 > sse2 > mat3a > Mat3A**

# Module: f32::sse2::mat3a::Mat3A

## Contents

**Functions**

- [`col_mut`](#col_mut) - Returns a mutable reference to the matrix column for the given `index`.
- [`from_angle`](#from_angle) - Creates an affine transformation matrix from the given 2D rotation `angle` (in
- [`from_axis_angle`](#from_axis_angle) - Creates a 3D rotation matrix from a normalized rotation `axis` and `angle` (in
- [`from_cols`](#from_cols) - Creates a 3x3 matrix from three column vectors.
- [`from_cols_array`](#from_cols_array) - Creates a 3x3 matrix from a `[f32; 9]` array stored in column major order.
- [`from_cols_slice`](#from_cols_slice) - Creates a 3x3 matrix from the first 9 values in `slice`.
- [`from_diagonal`](#from_diagonal) - Creates a 3x3 matrix with its diagonal set to `diagonal` and all other entries set to 0.
- [`from_quat`](#from_quat) - Creates a 3D rotation matrix from the given quaternion.
- [`from_rotation_x`](#from_rotation_x) - Creates a 3D rotation matrix from `angle` (in radians) around the x axis.
- [`from_rotation_y`](#from_rotation_y) - Creates a 3D rotation matrix from `angle` (in radians) around the y axis.
- [`from_rotation_z`](#from_rotation_z) - Creates a 3D rotation matrix from `angle` (in radians) around the z axis.
- [`from_rows`](#from_rows) - Creates a 3x3 matrix from three row vectors.
- [`from_rows_array`](#from_rows_array) - Creates a 3x3 matrix from a `[f32; 9]` array stored in row major order.
- [`from_rows_slice`](#from_rows_slice) - Creates a 3x3 matrix from the first 9 values in `slice`, stored in row
- [`from_scale`](#from_scale) - Creates an affine transformation matrix from the given non-uniform 2D `scale`.
- [`from_scale_angle_translation`](#from_scale_angle_translation) - Creates an affine transformation matrix from the given 2D `scale`, rotation `angle` (in
- [`from_translation`](#from_translation) - Creates an affine transformation matrix from the given 2D `translation`.
- [`inverse_or_zero`](#inverse_or_zero) - Returns the inverse of `self` or `Mat3A::ZERO` if the matrix is not
- [`row`](#row) - Returns the matrix row for the given `index`.
- [`set_row`](#set_row) - Sets the matrix row for the given `index`.
- [`to_cols_array`](#to_cols_array) - Creates a `[f32; 9]` array storing data in column major order.
- [`to_rows_array`](#to_rows_array) - Creates a `[f32; 9]` array storing data in row major order.
- [`transform_point2`](#transform_point2) - Transforms the given 2D vector as a point.
- [`transform_vector2`](#transform_vector2) - Rotates the given 2D vector.
- [`try_inverse`](#try_inverse) - Returns the inverse of `self` or `None` if the matrix is not invertible, or if

---

## glam::f32::sse2::mat3a::Mat3A::col_mut

*Function*

Returns a mutable reference to the matrix column for the given `index`.

# Panics

Panics if `index` is greater than 2.

```rust
fn col_mut(self: & mut Self, index: usize) -> & mut Vec3A
```



## glam::f32::sse2::mat3a::Mat3A::from_angle

*Function*

Creates an affine transformation matrix from the given 2D rotation `angle` (in
radians).

The resulting matrix can be used to transform 2D points and vectors. See
[`Self::transform_point2()`] and [`Self::transform_vector2()`].

```rust
fn from_angle(angle: f32) -> Self
```



## glam::f32::sse2::mat3a::Mat3A::from_axis_angle

*Function*

Creates a 3D rotation matrix from a normalized rotation `axis` and `angle` (in
radians).

# Panics

Will panic if `axis` is not normalized when `glam_assert` is enabled.

```rust
fn from_axis_angle(axis: Vec3, angle: f32) -> Self
```



## glam::f32::sse2::mat3a::Mat3A::from_cols

*Function*

Creates a 3x3 matrix from three column vectors.

See also [`Self::from_rows`] when the data is in row major order.

```rust
fn from_cols(x_axis: Vec3A, y_axis: Vec3A, z_axis: Vec3A) -> Self
```



## glam::f32::sse2::mat3a::Mat3A::from_cols_array

*Function*

Creates a 3x3 matrix from a `[f32; 9]` array stored in column major order.

If the data is in row major order use [`Self::from_rows_array`] instead.

```rust
fn from_cols_array(m: &[f32; 9]) -> Self
```



## glam::f32::sse2::mat3a::Mat3A::from_cols_slice

*Function*

Creates a 3x3 matrix from the first 9 values in `slice`.

See also [`Self::from_rows_slice`] when the slice is in row major order.

# Panics

Panics if `slice` is less than 9 elements long.

```rust
fn from_cols_slice(slice: &[f32]) -> Self
```



## glam::f32::sse2::mat3a::Mat3A::from_diagonal

*Function*

Creates a 3x3 matrix with its diagonal set to `diagonal` and all other entries set to 0.

```rust
fn from_diagonal(diagonal: Vec3) -> Self
```



## glam::f32::sse2::mat3a::Mat3A::from_quat

*Function*

Creates a 3D rotation matrix from the given quaternion.

# Panics

Will panic if `rotation` is not normalized when `glam_assert` is enabled.

```rust
fn from_quat(rotation: Quat) -> Self
```



## glam::f32::sse2::mat3a::Mat3A::from_rotation_x

*Function*

Creates a 3D rotation matrix from `angle` (in radians) around the x axis.

```rust
fn from_rotation_x(angle: f32) -> Self
```



## glam::f32::sse2::mat3a::Mat3A::from_rotation_y

*Function*

Creates a 3D rotation matrix from `angle` (in radians) around the y axis.

```rust
fn from_rotation_y(angle: f32) -> Self
```



## glam::f32::sse2::mat3a::Mat3A::from_rotation_z

*Function*

Creates a 3D rotation matrix from `angle` (in radians) around the z axis.

```rust
fn from_rotation_z(angle: f32) -> Self
```



## glam::f32::sse2::mat3a::Mat3A::from_rows

*Function*

Creates a 3x3 matrix from three row vectors.

Matrices are stored in column major order, so the given rows are permuted into
the matrix layout. Use [`Self::from_cols`] instead when the data is already in
column major order.

```rust
fn from_rows(row0: Vec3A, row1: Vec3A, row2: Vec3A) -> Self
```



## glam::f32::sse2::mat3a::Mat3A::from_rows_array

*Function*

Creates a 3x3 matrix from a `[f32; 9]` array stored in row major order.

Matrices are stored in column major order, so the array is permuted into the
matrix layout. Use [`Self::from_cols_array`] instead when the data is already in
column major order.

```rust
fn from_rows_array(m: &[f32; 9]) -> Self
```



## glam::f32::sse2::mat3a::Mat3A::from_rows_slice

*Function*

Creates a 3x3 matrix from the first 9 values in `slice`, stored in row
major order.

Matrices are stored in column major order, so the slice is permuted into the
matrix layout. Use [`Self::from_cols_slice`] instead when the slice is already in
column major order.

# Panics

Panics if `slice` is less than 9 elements long.

```rust
fn from_rows_slice(slice: &[f32]) -> Self
```



## glam::f32::sse2::mat3a::Mat3A::from_scale

*Function*

Creates an affine transformation matrix from the given non-uniform 2D `scale`.

The resulting matrix can be used to transform 2D points and vectors. See
[`Self::transform_point2()`] and [`Self::transform_vector2()`].

# Panics

Will panic if all elements of `scale` are zero when `glam_assert` is enabled.

```rust
fn from_scale(scale: Vec2) -> Self
```



## glam::f32::sse2::mat3a::Mat3A::from_scale_angle_translation

*Function*

Creates an affine transformation matrix from the given 2D `scale`, rotation `angle` (in
radians) and `translation`.

The resulting matrix can be used to transform 2D points and vectors. See
[`Self::transform_point2()`] and [`Self::transform_vector2()`].

```rust
fn from_scale_angle_translation(scale: Vec2, angle: f32, translation: Vec2) -> Self
```



## glam::f32::sse2::mat3a::Mat3A::from_translation

*Function*

Creates an affine transformation matrix from the given 2D `translation`.

The resulting matrix can be used to transform 2D points and vectors. See
[`Self::transform_point2()`] and [`Self::transform_vector2()`].

```rust
fn from_translation(translation: Vec2) -> Self
```



## glam::f32::sse2::mat3a::Mat3A::inverse_or_zero

*Function*

Returns the inverse of `self` or `Mat3A::ZERO` if the matrix is not
invertible, or if the inverse is not finite.

```rust
fn inverse_or_zero(self: &Self) -> Self
```



## glam::f32::sse2::mat3a::Mat3A::row

*Function*

Returns the matrix row for the given `index`.

See also [`Self::set_row`] when you need to change the row.

# Panics

Panics if `index` is greater than 2.

```rust
fn row(self: &Self, index: usize) -> Vec3A
```



## glam::f32::sse2::mat3a::Mat3A::set_row

*Function*

Sets the matrix row for the given `index`.

Matrices are stored in column major order, so the row is spread across all
3 columns and writing it touches every column. Use [`Self::col_mut`]
instead when you can work with columns. See also [`Self::row`].

# Panics

Panics if `index` is greater than 2.

```rust
fn set_row(self: & mut Self, index: usize, row: Vec3A)
```



## glam::f32::sse2::mat3a::Mat3A::to_cols_array

*Function*

Creates a `[f32; 9]` array storing data in column major order.

If you require the data in row major order use [`Self::to_rows_array`] instead.

```rust
fn to_cols_array(self: &Self) -> [f32; 9]
```



## glam::f32::sse2::mat3a::Mat3A::to_rows_array

*Function*

Creates a `[f32; 9]` array storing data in row major order.

Matrices are stored in column major order, so the array is permuted out of the
column major storage. Use [`Self::to_cols_array`] instead when you want data in
column major order.

```rust
fn to_rows_array(self: &Self) -> [f32; 9]
```



## glam::f32::sse2::mat3a::Mat3A::transform_point2

*Function*

Transforms the given 2D vector as a point.

This is the equivalent of multiplying `rhs` as a 3D vector where `z` is `1`.

This method assumes that `self` contains a valid affine transform.

# Panics

Will panic if the 2nd row of `self` is not `(0, 0, 1)` when `glam_assert` is enabled.

```rust
fn transform_point2(self: &Self, rhs: Vec2) -> Vec2
```



## glam::f32::sse2::mat3a::Mat3A::transform_vector2

*Function*

Rotates the given 2D vector.

This is the equivalent of multiplying `rhs` as a 3D vector where `z` is `0`.

This method assumes that `self` contains a valid affine transform.

# Panics

Will panic if the 2nd row of `self` is not `(0, 0, 1)` when `glam_assert` is enabled.

```rust
fn transform_vector2(self: &Self, rhs: Vec2) -> Vec2
```



## glam::f32::sse2::mat3a::Mat3A::try_inverse

*Function*

Returns the inverse of `self` or `None` if the matrix is not invertible, or if
the inverse is not finite.

```rust
fn try_inverse(self: &Self) -> Option<Self>
```



