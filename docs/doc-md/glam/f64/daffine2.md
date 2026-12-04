**glam > f64 > daffine2**

# Module: f64::daffine2

## Contents

**Structs**

- [`DAffine2`](#daffine2) - A 2D affine transform, which can represent translation, rotation, scaling and shear.

---

## glam::f64::daffine2::DAffine2

*Struct*

A 2D affine transform, which can represent translation, rotation, scaling and shear.

**Fields:**
- `matrix2: crate::DMat2`
- `translation: crate::DVec2`

**Methods:**

- `fn from_cols(x_axis: DVec2, y_axis: DVec2, z_axis: DVec2) -> Self` - Creates an affine transform from three column vectors.
- `fn from_cols_array(m: &[f64; 6]) -> Self` - Creates an affine transform from a `[f64; 6]` array stored in column major order.
- `fn to_cols_array(self: &Self) -> [f64; 6]` - Creates a `[f64; 6]` array storing data in column major order.
- `fn from_cols_array_2d(m: &[[f64; 2]; 3]) -> Self` - Creates an affine transform from a `[[f64; 2]; 3]`
- `fn to_cols_array_2d(self: &Self) -> [[f64; 2]; 3]` - Creates a `[[f64; 2]; 3]` 2D array storing data in
- `fn from_cols_slice(slice: &[f64]) -> Self` - Creates an affine transform from the first 6 values in `slice`.
- `fn write_cols_to_slice(self: &Self, slice: & mut [f64])` - Writes the columns of `self` to the first 6 elements in `slice`.
- `fn from_scale(scale: DVec2) -> Self` - Creates an affine transform that changes scale.
- `fn from_angle(angle: f64) -> Self` - Creates an affine transform from the given rotation `angle`.
- `fn from_translation(translation: DVec2) -> Self` - Creates an affine transformation from the given 2D `translation`.
- `fn from_mat2(matrix2: DMat2) -> Self` - Creates an affine transform from a 2x2 matrix (expressing scale, shear and rotation)
- `fn from_mat2_translation(matrix2: DMat2, translation: DVec2) -> Self` - Creates an affine transform from a 2x2 matrix (expressing scale, shear and rotation) and a
- `fn from_scale_angle_translation(scale: DVec2, angle: f64, translation: DVec2) -> Self` - Creates an affine transform from the given 2D `scale`, rotation `angle` (in radians) and
- `fn from_angle_translation(angle: f64, translation: DVec2) -> Self` - Creates an affine transform from the given 2D rotation `angle` (in radians) and
- `fn from_mat3(m: DMat3) -> Self` - The given `DMat3` must be an affine transform,
- `fn to_scale_angle_translation(self: &Self) -> (DVec2, f64, DVec2)` - Extracts `scale`, `angle` and `translation` from `self`.
- `fn transform_point2(self: &Self, rhs: DVec2) -> DVec2` - Transforms the given 2D point, applying shear, scale, rotation and translation.
- `fn transform_vector2(self: &Self, rhs: DVec2) -> DVec2` - Transforms the given 2D vector, applying shear, scale and rotation (but NOT
- `fn is_finite(self: &Self) -> bool` - Returns `true` if, and only if, all elements are finite.
- `fn is_nan(self: &Self) -> bool` - Returns `true` if any elements are `NaN`.
- `fn abs_diff_eq(self: &Self, rhs: Self, max_abs_diff: f64) -> bool` - Returns true if the absolute difference of all elements between `self` and `rhs`
- `fn inverse(self: &Self) -> Self` - Return the inverse of this transform.
- `fn as_affine2(self: &Self) -> crate::Affine2` - Casts all elements of `self` to `f32`.

**Traits:** Copy, Zeroable, Pod

**Trait Implementations:**

- **AbsDiffEq**
  - `fn default_epsilon() -> <Self as >::Epsilon`
  - `fn abs_diff_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon) -> bool`
- **UlpsEq**
  - `fn default_max_ulps() -> u32`
  - `fn ulps_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon, max_ulps: u32) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, rhs: &Self) -> bool`
- **Product**
  - `fn product<I>(iter: I) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: &Self) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: &DMat3) -> DMat3`
- **Default**
  - `fn default() -> Self`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: &Self)`
- **RelativeEq**
  - `fn default_max_relative() -> <Self as >::Epsilon`
  - `fn relative_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon, max_relative: <Self as >::Epsilon) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: Self) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: DMat3) -> <Self as >::Output`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: Self)`



