**glam > f32 > sse2 > mat4**

# Module: f32::sse2::mat4

## Contents

**Structs**

- [`Mat4`](#mat4) - A 4x4 column major matrix.

**Functions**

- [`mat4`](#mat4) - Creates a 4x4 matrix from four column vectors.

---

## glam::f32::sse2::mat4::Mat4

*Struct*

A 4x4 column major matrix.

If you are primarily dealing with 3D affine transformations
considering using [`Affine3A`](crate::Affine3A) which is faster than a 4x4 matrix
for some affine operations.

Affine transformations including 3D translation, rotation and scale can be created
using methods such as [`Self::from_translation()`], [`Self::from_quat()`],
[`Self::from_scale()`] and [`Self::from_scale_rotation_translation()`].

The [`Self::transform_point3()`] and [`Self::transform_vector3()`] convenience methods
are provided for performing affine transformations on 3D vectors and points. These
multiply 3D inputs as 4D vectors with an implicit `w` value of `1` for points and `0`
for vectors respectively. These methods assume that `Self` contains a valid affine
transform.

SIMD vector types are used for storage on supported platforms.

This type is 16 byte aligned.

**Fields:**
- `x_axis: crate::Vec4`
- `y_axis: crate::Vec4`
- `z_axis: crate::Vec4`
- `w_axis: crate::Vec4`

**Methods:**

- `fn from_cols(x_axis: Vec4, y_axis: Vec4, z_axis: Vec4, w_axis: Vec4) -> Self` - Creates a 4x4 matrix from four column vectors.
- `fn from_rows(row0: Vec4, row1: Vec4, row2: Vec4, row3: Vec4) -> Self` - Creates a 4x4 matrix from four row vectors.
- `fn from_cols_array(m: &[f32; 16]) -> Self` - Creates a 4x4 matrix from a `[f32; 16]` array stored in column major order.
- `fn to_cols_array(self: &Self) -> [f32; 16]` - Creates a `[f32; 16]` array storing data in column major order.
- `fn from_cols_array_2d(m: &[[f32; 4]; 4]) -> Self` - Creates a 4x4 matrix from a `[[f32; 4]; 4]` 4D array stored in column major order.
- `fn to_cols_array_2d(self: &Self) -> [[f32; 4]; 4]` - Creates a `[[f32; 4]; 4]` 4D array storing data in column major order.
- `fn from_rows_array(m: &[f32; 16]) -> Self` - Creates a 4x4 matrix from a `[f32; 16]` array stored in row major order.
- `fn to_rows_array(self: &Self) -> [f32; 16]` - Creates a `[f32; 16]` array storing data in row major order.
- `fn from_diagonal(diagonal: Vec4) -> Self` - Creates a 4x4 matrix with its diagonal set to `diagonal` and all other entries set to 0.
- `fn from_scale_rotation_translation(scale: Vec3, rotation: Quat, translation: Vec3) -> Self` - Creates an affine transformation matrix from the given 3D `scale`, `rotation` and
- `fn from_rotation_translation(rotation: Quat, translation: Vec3) -> Self` - Creates an affine transformation matrix from the given 3D `translation`.
- `fn to_scale_rotation_translation(self: &Self) -> (Vec3, Quat, Vec3)` - Extracts `scale`, `rotation` and `translation` from `self`. The input matrix is
- `fn from_quat(rotation: Quat) -> Self` - Creates an affine transformation matrix from the given `rotation` quaternion.
- `fn from_mat3(m: Mat3) -> Self` - Creates an affine transformation matrix from the given 3x3 linear transformation
- `fn from_mat3_translation(mat3: Mat3, translation: Vec3) -> Self` - Creates an affine transformation matrics from a 3x3 matrix (expressing scale, shear and
- `fn from_mat3a(m: Mat3A) -> Self` - Creates an affine transformation matrix from the given 3x3 linear transformation
- `fn from_translation(translation: Vec3) -> Self` - Creates an affine transformation matrix from the given 3D `translation`.
- `fn from_axis_angle(axis: Vec3, angle: f32) -> Self` - Creates an affine transformation matrix containing a 3D rotation around a normalized
- `fn from_euler(order: EulerRot, a: f32, b: f32, c: f32) -> Self` - Creates a affine transformation matrix containing a rotation from the given euler
- `fn to_euler(self: &Self, order: EulerRot) -> (f32, f32, f32)` - Extract Euler angles with the given Euler rotation order.
- `fn from_rotation_x(angle: f32) -> Self` - Creates an affine transformation matrix containing a 3D rotation around the x axis of
- `fn from_rotation_y(angle: f32) -> Self` - Creates an affine transformation matrix containing a 3D rotation around the y axis of
- `fn from_rotation_z(angle: f32) -> Self` - Creates an affine transformation matrix containing a 3D rotation around the z axis of
- `fn from_scale(scale: Vec3) -> Self` - Creates an affine transformation matrix containing the given 3D non-uniform `scale`.
- `fn from_cols_slice(slice: &[f32]) -> Self` - Creates a 4x4 matrix from the first 16 values in `slice`.
- `fn write_cols_to_slice(self: &Self, slice: & mut [f32])` - Writes the columns of `self` to the first 16 elements in `slice`.
- `fn from_rows_slice(slice: &[f32]) -> Self` - Creates a 4x4 matrix from the first 16 values in `slice`, stored in row
- `fn col(self: &Self, index: usize) -> Vec4` - Returns the matrix column for the given `index`.
- `fn col_mut(self: & mut Self, index: usize) -> & mut Vec4` - Returns a mutable reference to the matrix column for the given `index`.
- `fn row(self: &Self, index: usize) -> Vec4` - Returns the matrix row for the given `index`.
- `fn set_row(self: & mut Self, index: usize, row: Vec4)` - Sets the matrix row for the given `index`.
- `fn is_finite(self: &Self) -> bool` - Returns `true` if, and only if, all elements are finite.
- `fn is_nan(self: &Self) -> bool` - Returns `true` if any elements are `NaN`.
- `fn transpose(self: &Self) -> Self` - Returns the transpose of `self`.
- `fn diagonal(self: &Self) -> Vec4` - Returns the diagonal of `self`.
- `fn determinant(self: &Self) -> f32` - Returns the determinant of `self`.
- `fn inverse(self: &Self) -> Self` - Returns the inverse of `self`.
- `fn try_inverse(self: &Self) -> Option<Self>` - Returns the inverse of `self` or `None` if the matrix is not invertible, or if
- `fn inverse_or_zero(self: &Self) -> Self` - Returns the inverse of `self` or `Mat4::ZERO` if the matrix is not
- `fn look_to_lh(eye: Vec3, dir: Vec3, up: Vec3) -> Self` - Creates a left-handed view matrix using a camera position, a facing direction and an up
- `fn look_to_rh(eye: Vec3, dir: Vec3, up: Vec3) -> Self` - Creates a right-handed view matrix using a camera position, a facing direction, and an up
- `fn look_at_lh(eye: Vec3, center: Vec3, up: Vec3) -> Self` - Creates a left-handed view matrix using a camera position, a focal points and an up
- `fn look_at_rh(eye: Vec3, center: Vec3, up: Vec3) -> Self` - Creates a right-handed view matrix using a camera position, a focal point, and an up
- `fn frustum_rh_gl(left: f32, right: f32, bottom: f32, top: f32, z_near: f32, z_far: f32) -> Self` - Creates a right-handed perspective projection matrix with [-1,1] depth range.
- `fn frustum_lh(left: f32, right: f32, bottom: f32, top: f32, z_near: f32, z_far: f32) -> Self` - Creates a left-handed perspective projection matrix with `[0,1]` depth range.
- `fn frustum_rh(left: f32, right: f32, bottom: f32, top: f32, z_near: f32, z_far: f32) -> Self` - Creates a right-handed perspective projection matrix with `[0,1]` depth range.
- `fn perspective_rh_gl(fov_y_radians: f32, aspect_ratio: f32, z_near: f32, z_far: f32) -> Self` - Creates a right-handed perspective projection matrix with `[-1,1]` depth range.
- `fn perspective_lh(fov_y_radians: f32, aspect_ratio: f32, z_near: f32, z_far: f32) -> Self` - Creates a left-handed perspective projection matrix with `[0,1]` depth range.
- `fn perspective_rh(fov_y_radians: f32, aspect_ratio: f32, z_near: f32, z_far: f32) -> Self` - Creates a right-handed perspective projection matrix with `[0,1]` depth range.
- `fn perspective_infinite_lh(fov_y_radians: f32, aspect_ratio: f32, z_near: f32) -> Self` - Creates an infinite left-handed perspective projection matrix with `[0,1]` depth range.
- `fn perspective_infinite_reverse_lh(fov_y_radians: f32, aspect_ratio: f32, z_near: f32) -> Self` - Creates an infinite reverse left-handed perspective projection matrix with `[0,1]` depth range.
- `fn perspective_infinite_rh(fov_y_radians: f32, aspect_ratio: f32, z_near: f32) -> Self` - Creates an infinite right-handed perspective projection matrix with `[0,1]` depth range.
- `fn perspective_infinite_reverse_rh(fov_y_radians: f32, aspect_ratio: f32, z_near: f32) -> Self` - Creates an infinite reverse right-handed perspective projection matrix with `[0,1]` depth range.
- `fn orthographic_rh_gl(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> Self` - Creates a right-handed orthographic projection matrix with `[-1,1]` depth
- `fn orthographic_lh(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> Self` - Creates a left-handed orthographic projection matrix with `[0,1]` depth range.
- `fn orthographic_rh(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> Self` - Creates a right-handed orthographic projection matrix with `[0,1]` depth range.
- `fn project_point3(self: &Self, rhs: Vec3) -> Vec3` - Transforms the given 3D vector as a point, applying perspective correction.
- `fn transform_point3(self: &Self, rhs: Vec3) -> Vec3` - Transforms the given 3D vector as a point.
- `fn transform_vector3(self: &Self, rhs: Vec3) -> Vec3` - Transforms the given 3D vector as a direction.
- `fn project_point3a(self: &Self, rhs: Vec3A) -> Vec3A` - Transforms the given [`Vec3A`] as a 3D point, applying perspective correction.
- `fn transform_point3a(self: &Self, rhs: Vec3A) -> Vec3A` - Transforms the given [`Vec3A`] as 3D point.
- `fn transform_vector3a(self: &Self, rhs: Vec3A) -> Vec3A` - Transforms the given [`Vec3A`] as 3D vector.
- `fn mul_vec4(self: &Self, rhs: Vec4) -> Vec4` - Transforms a 4D vector.
- `fn mul_transpose_vec4(self: &Self, rhs: Vec4) -> Vec4` - Transforms a 4D vector by the transpose of `self`.
- `fn mul_mat4(self: &Self, rhs: &Self) -> Self` - Multiplies two 4x4 matrices.
- `fn add_mat4(self: &Self, rhs: &Self) -> Self` - Adds two 4x4 matrices.
- `fn sub_mat4(self: &Self, rhs: &Self) -> Self` - Subtracts two 4x4 matrices.
- `fn mul_scalar(self: &Self, rhs: f32) -> Self` - Multiplies a 4x4 matrix by a scalar.
- `fn mul_diagonal_scale(self: &Self, scale: Vec4) -> Self` - Multiply `self` by a scaling vector `scale`.
- `fn div_scalar(self: &Self, rhs: f32) -> Self` - Divides a 4x4 matrix by a scalar.
- `fn recip(self: &Self) -> Self` - Returns a matrix containing the reciprocal `1.0/n` of each element of `self`.
- `fn abs_diff_eq(self: &Self, rhs: Self, max_abs_diff: f32) -> bool` - Returns true if the absolute difference of all elements between `self` and `rhs`
- `fn abs(self: &Self) -> Self` - Takes the absolute value of each element in `self`
- `fn as_dmat4(self: &Self) -> DMat4`

**Traits:** ShaderType, Copy, Zeroable, Pod, ShaderSize

**Trait Implementations:**

- **From**
  - `fn from(m: Affine3A) -> Self`
- **Neg**
  - `fn neg(self: Self) -> <Self as >::Output`
- **Mul**
  - `fn mul(self: Self, rhs: Self) -> Self`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: f32)`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, rhs: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut fmt::Formatter) -> fmt::Result`
- **Mul**
  - `fn mul(self: Self, rhs: Affine3) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: &Self)`
- **Sub**
  - `fn sub(self: Self, rhs: &Self) -> Self`
- **AbsDiffEq**
  - `fn default_epsilon() -> <Self as >::Epsilon`
  - `fn abs_diff_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon) -> bool`
- **UlpsEq**
  - `fn default_max_ulps() -> u32`
  - `fn ulps_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon, max_ulps: u32) -> bool`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: Self)`
- **FromMatrixParts**
  - `fn from_parts(parts: [[f32; 4]; 4]) -> Self`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut $crate::private::Reader<B>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Add**
  - `fn add(self: Self, rhs: Self) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: Affine3)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: &Affine3A)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: &f32)`
- **Div**
  - `fn div(self: Self, rhs: &f32) -> Self`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: Vec4) -> <Self as >::Output`
- **Product**
  - `fn product<I>(iter: I) -> Self`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut [f32; 16]`
- **Mul**
  - `fn mul(self: Self, rhs: Affine3A) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: f32) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: Self)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: &Self)`
- **Mul**
  - `fn mul(self: Self, rhs: &Self) -> Self`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **AsMutMatrixParts**
  - `fn as_mut_parts(self: & mut Self) -> & mut [[f32; 4]; 4]`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut $crate::private::Writer<B>)`
- **Mul**
  - `fn mul(self: Self, rhs: &Affine3) -> Self`
- **From**
  - `fn from(m: Affine3) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: Affine3A)`
- **Sub**
  - `fn sub(self: Self, rhs: Self) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: f32)`
- **RelativeEq**
  - `fn default_max_relative() -> <Self as >::Epsilon`
  - `fn relative_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon, max_relative: <Self as >::Epsilon) -> bool`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: &f32)`
- **Product**
  - `fn product<I>(iter: I) -> Self`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[f32; 16]`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Add**
  - `fn add(self: Self, rhs: &Self) -> Self`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: Self)`
- **Div**
  - `fn div(self: Self, rhs: f32) -> Self`
- **AsRefMatrixParts**
  - `fn as_ref_parts(self: &Self) -> &[[f32; 4]; 4]`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: &Self)`
- **Mul**
  - `fn mul(self: Self, rhs: &Vec4) -> Vec4`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut $crate::private::Reader<B>) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: &Affine3A) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: &Affine3)`
- **Mul**
  - `fn mul(self: Self, rhs: &f32) -> Self`



## glam::f32::sse2::mat4::mat4

*Function*

Creates a 4x4 matrix from four column vectors.

```rust
fn mat4(x_axis: crate::Vec4, y_axis: crate::Vec4, z_axis: crate::Vec4, w_axis: crate::Vec4) -> Mat4
```



