**glam > f64 > dmat2**

# Module: f64::dmat2

## Contents

**Structs**

- [`DMat2`](#dmat2) - A 2x2 column major matrix.

**Functions**

- [`dmat2`](#dmat2) - Creates a 2x2 matrix from two column vectors.

---

## glam::f64::dmat2::DMat2

*Struct*

A 2x2 column major matrix.

**Fields:**
- `x_axis: crate::DVec2`
- `y_axis: crate::DVec2`

**Methods:**

- `fn from_cols(x_axis: DVec2, y_axis: DVec2) -> Self` - Creates a 2x2 matrix from two column vectors.
- `fn from_rows(row0: DVec2, row1: DVec2) -> Self` - Creates a 2x2 matrix from two row vectors.
- `fn from_cols_array(m: &[f64; 4]) -> Self` - Creates a 2x2 matrix from a `[f64; 4]` array stored in column major order.
- `fn to_cols_array(self: &Self) -> [f64; 4]` - Creates a `[f64; 4]` array storing data in column major order.
- `fn from_cols_array_2d(m: &[[f64; 2]; 2]) -> Self` - Creates a 2x2 matrix from a `[[f64; 2]; 2]` 2D array stored in column major order.
- `fn to_cols_array_2d(self: &Self) -> [[f64; 2]; 2]` - Creates a `[[f64; 2]; 2]` 2D array storing data in column major order.
- `fn from_rows_array(m: &[f64; 4]) -> Self` - Creates a 2x2 matrix from a `[f64; 4]` array stored in row major order.
- `fn to_rows_array(self: &Self) -> [f64; 4]` - Creates a `[f64; 4]` array storing data in row major order.
- `fn from_diagonal(diagonal: DVec2) -> Self` - Creates a 2x2 matrix with its diagonal set to `diagonal` and all other entries set to 0.
- `fn from_scale_angle(scale: DVec2, angle: f64) -> Self` - Creates a 2x2 matrix containing the combining non-uniform `scale` and rotation of
- `fn from_angle(angle: f64) -> Self` - Creates a 2x2 matrix containing a rotation of `angle` (in radians).
- `fn from_mat3(m: DMat3) -> Self` - Creates a 2x2 matrix from a 3x3 matrix, discarding the 2nd row and column.
- `fn from_mat3_minor(m: DMat3, i: usize, j: usize) -> Self` - Creates a 2x2 matrix from the minor of the given 3x3 matrix, discarding the `i`th column
- `fn from_cols_slice(slice: &[f64]) -> Self` - Creates a 2x2 matrix from the first 4 values in `slice`.
- `fn write_cols_to_slice(self: &Self, slice: & mut [f64])` - Writes the columns of `self` to the first 4 elements in `slice`.
- `fn from_rows_slice(slice: &[f64]) -> Self` - Creates a 2x2 matrix from the first 4 values in `slice`, stored in row
- `fn col(self: &Self, index: usize) -> DVec2` - Returns the matrix column for the given `index`.
- `fn col_mut(self: & mut Self, index: usize) -> & mut DVec2` - Returns a mutable reference to the matrix column for the given `index`.
- `fn row(self: &Self, index: usize) -> DVec2` - Returns the matrix row for the given `index`.
- `fn set_row(self: & mut Self, index: usize, row: DVec2)` - Sets the matrix row for the given `index`.
- `fn is_finite(self: &Self) -> bool` - Returns `true` if, and only if, all elements are finite.
- `fn is_nan(self: &Self) -> bool` - Returns `true` if any elements are `NaN`.
- `fn transpose(self: &Self) -> Self` - Returns the transpose of `self`.
- `fn diagonal(self: &Self) -> DVec2` - Returns the diagonal of `self`.
- `fn determinant(self: &Self) -> f64` - Returns the determinant of `self`.
- `fn inverse(self: &Self) -> Self` - Returns the inverse of `self`.
- `fn try_inverse(self: &Self) -> Option<Self>` - Returns the inverse of `self` or `None` if the matrix is not invertible, or if
- `fn inverse_or_zero(self: &Self) -> Self` - Returns the inverse of `self` or `DMat2::ZERO` if the matrix is not
- `fn mul_vec2(self: &Self, rhs: DVec2) -> DVec2` - Transforms a 2D vector.
- `fn mul_transpose_vec2(self: &Self, rhs: DVec2) -> DVec2` - Transforms a 2D vector by the transpose of `self`.
- `fn mul_mat2(self: &Self, rhs: &Self) -> Self` - Multiplies two 2x2 matrices.
- `fn add_mat2(self: &Self, rhs: &Self) -> Self` - Adds two 2x2 matrices.
- `fn sub_mat2(self: &Self, rhs: &Self) -> Self` - Subtracts two 2x2 matrices.
- `fn mul_scalar(self: &Self, rhs: f64) -> Self` - Multiplies a 2x2 matrix by a scalar.
- `fn mul_diagonal_scale(self: &Self, scale: DVec2) -> Self` - Multiply `self` by a scaling vector `scale`.
- `fn div_scalar(self: &Self, rhs: f64) -> Self` - Divides a 2x2 matrix by a scalar.
- `fn recip(self: &Self) -> Self` - Returns a matrix containing the reciprocal `1.0/n` of each element of `self`.
- `fn abs_diff_eq(self: &Self, rhs: Self, max_abs_diff: f64) -> bool` - Returns true if the absolute difference of all elements between `self` and `rhs`
- `fn abs(self: &Self) -> Self` - Takes the absolute value of each element in `self`
- `fn as_mat2(self: &Self) -> Mat2`

**Traits:** Pod, Copy, Zeroable

**Trait Implementations:**

- **Product**
  - `fn product<I>(iter: I) -> Self`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[f64; 4]`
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
  - `fn mul(self: Self, rhs: &DVec2) -> DVec2`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Mul**
  - `fn mul(self: Self, rhs: &f64) -> Self`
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
  - `fn mul_assign(self: & mut Self, rhs: &f64)`
- **Div**
  - `fn div(self: Self, rhs: &f64) -> Self`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **RelativeEq**
  - `fn default_max_relative() -> <Self as >::Epsilon`
  - `fn relative_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon, max_relative: <Self as >::Epsilon) -> bool`
- **Mul**
  - `fn mul(self: Self, rhs: DVec2) -> <Self as >::Output`
- **Product**
  - `fn product<I>(iter: I) -> Self`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut [f64; 4]`
- **Mul**
  - `fn mul(self: Self, rhs: f64) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: Self)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: &Self)`
- **Mul**
  - `fn mul(self: Self, rhs: &Self) -> Self`
- **Sub**
  - `fn sub(self: Self, rhs: Self) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: f64)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: &f64)`



## glam::f64::dmat2::dmat2

*Function*

Creates a 2x2 matrix from two column vectors.

```rust
fn dmat2(x_axis: crate::DVec2, y_axis: crate::DVec2) -> DMat2
```



