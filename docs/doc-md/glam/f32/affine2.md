**glam > f32 > affine2**

# Module: f32::affine2

## Contents

**Structs**

- [`Affine2`](#affine2) - A 2D affine transform, which can represent translation, rotation, scaling and shear.

---

## glam::f32::affine2::Affine2

*Struct*

A 2D affine transform, which can represent translation, rotation, scaling and shear.

**Fields:**
- `matrix2: crate::Mat2`
- `translation: crate::Vec2`

**Methods:**

- `fn from_cols(x_axis: Vec2, y_axis: Vec2, z_axis: Vec2) -> Self` - Creates an affine transform from three column vectors.
- `fn from_cols_array(m: &[f32; 6]) -> Self` - Creates an affine transform from a `[f32; 6]` array stored in column major order.
- `fn to_cols_array(self: &Self) -> [f32; 6]` - Creates a `[f32; 6]` array storing data in column major order.
- `fn from_cols_array_2d(m: &[[f32; 2]; 3]) -> Self` - Creates an affine transform from a `[[f32; 2]; 3]`
- `fn to_cols_array_2d(self: &Self) -> [[f32; 2]; 3]` - Creates a `[[f32; 2]; 3]` 2D array storing data in
- `fn from_cols_slice(slice: &[f32]) -> Self` - Creates an affine transform from the first 6 values in `slice`.
- `fn write_cols_to_slice(self: &Self, slice: & mut [f32])` - Writes the columns of `self` to the first 6 elements in `slice`.
- `fn from_scale(scale: Vec2) -> Self` - Creates an affine transform that changes scale.
- `fn from_angle(angle: f32) -> Self` - Creates an affine transform from the given rotation `angle`.
- `fn from_translation(translation: Vec2) -> Self` - Creates an affine transformation from the given 2D `translation`.
- `fn from_mat2(matrix2: Mat2) -> Self` - Creates an affine transform from a 2x2 matrix (expressing scale, shear and rotation)
- `fn from_mat2_translation(matrix2: Mat2, translation: Vec2) -> Self` - Creates an affine transform from a 2x2 matrix (expressing scale, shear and rotation) and a
- `fn from_scale_angle_translation(scale: Vec2, angle: f32, translation: Vec2) -> Self` - Creates an affine transform from the given 2D `scale`, rotation `angle` (in radians) and
- `fn from_angle_translation(angle: f32, translation: Vec2) -> Self` - Creates an affine transform from the given 2D rotation `angle` (in radians) and
- `fn from_mat3(m: Mat3) -> Self` - The given `Mat3` must be an affine transform,
- `fn from_mat3a(m: Mat3A) -> Self` - The given [`Mat3A`] must be an affine transform,
- `fn to_scale_angle_translation(self: &Self) -> (Vec2, f32, Vec2)` - Extracts `scale`, `angle` and `translation` from `self`.
- `fn transform_point2(self: &Self, rhs: Vec2) -> Vec2` - Transforms the given 2D point, applying shear, scale, rotation and translation.
- `fn transform_vector2(self: &Self, rhs: Vec2) -> Vec2` - Transforms the given 2D vector, applying shear, scale and rotation (but NOT
- `fn is_finite(self: &Self) -> bool` - Returns `true` if, and only if, all elements are finite.
- `fn is_nan(self: &Self) -> bool` - Returns `true` if any elements are `NaN`.
- `fn abs_diff_eq(self: &Self, rhs: Self, max_abs_diff: f32) -> bool` - Returns true if the absolute difference of all elements between `self` and `rhs`
- `fn inverse(self: &Self) -> Self` - Return the inverse of this transform.
- `fn as_daffine2(self: &Self) -> crate::DAffine2` - Casts all elements of `self` to `f64`.

**Traits:** Copy, Zeroable, AnyBitPattern

**Trait Implementations:**

- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **Mul**
  - `fn mul(self: Self, rhs: Self) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: Self)`
- **RelativeEq**
  - `fn default_max_relative() -> <Self as >::Epsilon`
  - `fn relative_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon, max_relative: <Self as >::Epsilon) -> bool`
- **Mul**
  - `fn mul(self: Self, rhs: Mat3A) -> <Self as >::Output`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Mul**
  - `fn mul(self: Self, rhs: &Mat3) -> Mat3`
- **Default**
  - `fn default() -> Self`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Mul**
  - `fn mul(self: Self, rhs: &Self) -> Self`
- **UlpsEq**
  - `fn default_max_ulps() -> u32`
  - `fn ulps_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon, max_ulps: u32) -> bool`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: &Self)`
- **AbsDiffEq**
  - `fn default_epsilon() -> <Self as >::Epsilon`
  - `fn abs_diff_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon) -> bool`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: &Mat3A) -> Mat3A`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Product**
  - `fn product<I>(iter: I) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: Mat3) -> <Self as >::Output`
- **PartialEq**
  - `fn eq(self: &Self, rhs: &Self) -> bool`



