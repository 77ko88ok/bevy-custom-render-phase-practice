**glam > f64 > dmat3**

# Module: f64::dmat3

## Contents

**Structs**

- [`DMat3`](#dmat3) - A 3x3 column major matrix.

**Functions**

- [`dmat3`](#dmat3) - Creates a 3x3 matrix from three column vectors.

---

## glam::f64::dmat3::DMat3

*Struct*

A 3x3 column major matrix.

This 3x3 matrix type features convenience methods for creating and using linear and
affine transformations. If you are primarily dealing with 2D affine transformations the
[`DAffine2`](crate::DAffine2) type is much faster and more space efficient than
using a 3x3 matrix.

Linear transformations including 3D rotation and scale can be created using methods
such as [`Self::from_diagonal()`], [`Self::from_quat()`], [`Self::from_axis_angle()`],
[`Self::from_rotation_x()`], [`Self::from_rotation_y()`], or
[`Self::from_rotation_z()`].

The resulting matrices can be use to transform 3D vectors using regular vector
multiplication.

Affine transformations including 2D translation, rotation and scale can be created
using methods such as [`Self::from_translation()`], [`Self::from_angle()`],
[`Self::from_scale()`] and [`Self::from_scale_angle_translation()`].

The [`Self::transform_point2()`] and [`Self::transform_vector2()`] convenience methods
are provided for performing affine transforms on 2D vectors and points. These multiply
2D inputs as 3D vectors with an implicit `z` value of `1` for points and `0` for
vectors respectively. These methods assume that `Self` contains a valid affine
transform.

**Fields:**
- `x_axis: crate::DVec3`
- `y_axis: crate::DVec3`
- `z_axis: crate::DVec3`

**Methods:**

- `fn from_cols(x_axis: DVec3, y_axis: DVec3, z_axis: DVec3) -> Self` - Creates a 3x3 matrix from three column vectors.
- `fn from_rows(row0: DVec3, row1: DVec3, row2: DVec3) -> Self` - Creates a 3x3 matrix from three row vectors.
- `fn from_cols_array(m: &[f64; 9]) -> Self` - Creates a 3x3 matrix from a `[f64; 9]` array stored in column major order.
- `fn to_cols_array(self: &Self) -> [f64; 9]` - Creates a `[f64; 9]` array storing data in column major order.
- `fn from_cols_array_2d(m: &[[f64; 3]; 3]) -> Self` - Creates a 3x3 matrix from a `[[f64; 3]; 3]` 3D array stored in column major order.
- `fn to_cols_array_2d(self: &Self) -> [[f64; 3]; 3]` - Creates a `[[f64; 3]; 3]` 3D array storing data in column major order.
- `fn from_rows_array(m: &[f64; 9]) -> Self` - Creates a 3x3 matrix from a `[f64; 9]` array stored in row major order.
- `fn to_rows_array(self: &Self) -> [f64; 9]` - Creates a `[f64; 9]` array storing data in row major order.
- `fn from_diagonal(diagonal: DVec3) -> Self` - Creates a 3x3 matrix with its diagonal set to `diagonal` and all other entries set to 0.
- `fn from_mat4(m: DMat4) -> Self` - Creates a 3x3 matrix from a 4x4 matrix, discarding the 4th row and column.
- `fn from_mat4_minor(m: DMat4, i: usize, j: usize) -> Self` - Creates a 3x3 matrix from the minor of the given 4x4 matrix, discarding the `i`th column
- `fn from_quat(rotation: DQuat) -> Self` - Creates a 3D rotation matrix from the given quaternion.
- `fn from_axis_angle(axis: DVec3, angle: f64) -> Self` - Creates a 3D rotation matrix from a normalized rotation `axis` and `angle` (in
- `fn from_euler(order: EulerRot, a: f64, b: f64, c: f64) -> Self` - Creates a 3D rotation matrix from the given euler rotation sequence and the angles (in
- `fn to_euler(self: &Self, order: EulerRot) -> (f64, f64, f64)` - Extract Euler angles with the given Euler rotation order.
- `fn from_rotation_x(angle: f64) -> Self` - Creates a 3D rotation matrix from `angle` (in radians) around the x axis.
- `fn from_rotation_y(angle: f64) -> Self` - Creates a 3D rotation matrix from `angle` (in radians) around the y axis.
- `fn from_rotation_z(angle: f64) -> Self` - Creates a 3D rotation matrix from `angle` (in radians) around the z axis.
- `fn from_translation(translation: DVec2) -> Self` - Creates an affine transformation matrix from the given 2D `translation`.
- `fn from_angle(angle: f64) -> Self` - Creates an affine transformation matrix from the given 2D rotation `angle` (in
- `fn from_scale_angle_translation(scale: DVec2, angle: f64, translation: DVec2) -> Self` - Creates an affine transformation matrix from the given 2D `scale`, rotation `angle` (in
- `fn from_scale(scale: DVec2) -> Self` - Creates an affine transformation matrix from the given non-uniform 2D `scale`.
- `fn from_mat2(m: DMat2) -> Self` - Creates an affine transformation matrix from the given 2x2 matrix.
- `fn from_cols_slice(slice: &[f64]) -> Self` - Creates a 3x3 matrix from the first 9 values in `slice`.
- `fn write_cols_to_slice(self: &Self, slice: & mut [f64])` - Writes the columns of `self` to the first 9 elements in `slice`.
- `fn from_rows_slice(slice: &[f64]) -> Self` - Creates a 3x3 matrix from the first 9 values in `slice`, stored in row
- `fn col(self: &Self, index: usize) -> DVec3` - Returns the matrix column for the given `index`.
- `fn col_mut(self: & mut Self, index: usize) -> & mut DVec3` - Returns a mutable reference to the matrix column for the given `index`.
- `fn row(self: &Self, index: usize) -> DVec3` - Returns the matrix row for the given `index`.
- `fn set_row(self: & mut Self, index: usize, row: DVec3)` - Sets the matrix row for the given `index`.
- `fn is_finite(self: &Self) -> bool` - Returns `true` if, and only if, all elements are finite.
- `fn is_nan(self: &Self) -> bool` - Returns `true` if any elements are `NaN`.
- `fn transpose(self: &Self) -> Self` - Returns the transpose of `self`.
- `fn diagonal(self: &Self) -> DVec3` - Returns the diagonal of `self`.
- `fn determinant(self: &Self) -> f64` - Returns the determinant of `self`.
- `fn inverse(self: &Self) -> Self` - Returns the inverse of `self`.
- `fn try_inverse(self: &Self) -> Option<Self>` - Returns the inverse of `self` or `None` if the matrix is not invertible, or if
- `fn inverse_or_zero(self: &Self) -> Self` - Returns the inverse of `self` or `DMat3::ZERO` if the matrix is not
- `fn transform_point2(self: &Self, rhs: DVec2) -> DVec2` - Transforms the given 2D vector as a point.
- `fn transform_vector2(self: &Self, rhs: DVec2) -> DVec2` - Rotates the given 2D vector.
- `fn look_to_lh(dir: DVec3, up: DVec3) -> Self` - Creates a left-handed view matrix using a facing direction and an up direction.
- `fn look_to_rh(dir: DVec3, up: DVec3) -> Self` - Creates a right-handed view matrix using a facing direction and an up direction.
- `fn look_at_lh(eye: DVec3, center: DVec3, up: DVec3) -> Self` - Creates a left-handed view matrix using a camera position, a focal point and an up
- `fn look_at_rh(eye: DVec3, center: DVec3, up: DVec3) -> Self` - Creates a right-handed view matrix using a camera position, a focal point and an up
- `fn mul_vec3(self: &Self, rhs: DVec3) -> DVec3` - Transforms a 3D vector.
- `fn mul_transpose_vec3(self: &Self, rhs: DVec3) -> DVec3` - Transforms a 3D vector by the transpose of `self`.
- `fn mul_mat3(self: &Self, rhs: &Self) -> Self` - Multiplies two 3x3 matrices.
- `fn add_mat3(self: &Self, rhs: &Self) -> Self` - Adds two 3x3 matrices.
- `fn sub_mat3(self: &Self, rhs: &Self) -> Self` - Subtracts two 3x3 matrices.
- `fn mul_scalar(self: &Self, rhs: f64) -> Self` - Multiplies a 3x3 matrix by a scalar.
- `fn mul_diagonal_scale(self: &Self, scale: DVec3) -> Self` - Multiply `self` by a scaling vector `scale`.
- `fn div_scalar(self: &Self, rhs: f64) -> Self` - Divides a 3x3 matrix by a scalar.
- `fn recip(self: &Self) -> Self` - Returns a matrix containing the reciprocal `1.0/n` of each element of `self`.
- `fn abs_diff_eq(self: &Self, rhs: Self, max_abs_diff: f64) -> bool` - Returns true if the absolute difference of all elements between `self` and `rhs`
- `fn abs(self: &Self) -> Self` - Takes the absolute value of each element in `self`
- `fn as_mat3(self: &Self) -> Mat3`

**Traits:** Zeroable, Pod, Copy

**Trait Implementations:**

- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: &f64)`
- **Div**
  - `fn div(self: Self, rhs: &f64) -> Self`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **RelativeEq**
  - `fn default_max_relative() -> <Self as >::Epsilon`
  - `fn relative_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon, max_relative: <Self as >::Epsilon) -> bool`
- **Mul**
  - `fn mul(self: Self, rhs: DVec3) -> <Self as >::Output`
- **Product**
  - `fn product<I>(iter: I) -> Self`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut [f64; 9]`
- **Mul**
  - `fn mul(self: Self, rhs: f64) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: Self)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: &Self)`
- **Mul**
  - `fn mul(self: Self, rhs: &Self) -> Self`
- **From**
  - `fn from(m: DAffine2) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: &DAffine2) -> Self`
- **Sub**
  - `fn sub(self: Self, rhs: Self) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: f64)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: &f64)`
- **Product**
  - `fn product<I>(iter: I) -> Self`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[f64; 9]`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Add**
  - `fn add(self: Self, rhs: &Self) -> Self`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: Self)`
- **Div**
  - `fn div(self: Self, rhs: f64) -> Self`
- **AbsDiffEq**
  - `fn default_epsilon() -> <Self as >::Epsilon`
  - `fn abs_diff_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon) -> bool`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: &Self)`
- **UlpsEq**
  - `fn default_max_ulps() -> u32`
  - `fn ulps_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon, max_ulps: u32) -> bool`
- **Mul**
  - `fn mul(self: Self, rhs: &DVec3) -> DVec3`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Mul**
  - `fn mul(self: Self, rhs: &f64) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: &DAffine2)`
- **Neg**
  - `fn neg(self: Self) -> <Self as >::Output`
- **Mul**
  - `fn mul(self: Self, rhs: Self) -> Self`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: f64)`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, rhs: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut fmt::Formatter) -> fmt::Result`
- **Mul**
  - `fn mul(self: Self, rhs: DAffine2) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: &Self)`
- **Sub**
  - `fn sub(self: Self, rhs: &Self) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: Self)`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Add**
  - `fn add(self: Self, rhs: Self) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: DAffine2)`



## glam::f64::dmat3::dmat3

*Function*

Creates a 3x3 matrix from three column vectors.

```rust
fn dmat3(x_axis: crate::DVec3, y_axis: crate::DVec3, z_axis: crate::DVec3) -> DMat3
```



