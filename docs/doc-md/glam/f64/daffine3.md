**glam > f64 > daffine3**

# Module: f64::daffine3

## Contents

**Structs**

- [`DAffine3`](#daffine3) - A 3D affine transform, which can represent translation, rotation, scaling and shear.

---

## glam::f64::daffine3::DAffine3

*Struct*

A 3D affine transform, which can represent translation, rotation, scaling and shear.

**Fields:**
- `matrix3: crate::DMat3`
- `translation: crate::DVec3`

**Methods:**

- `fn from_cols(x_axis: DVec3, y_axis: DVec3, z_axis: DVec3, w_axis: DVec3) -> Self` - Creates an affine transform from three column vectors.
- `fn from_cols_array(m: &[f64; 12]) -> Self` - Creates an affine transform from a `[f64; 12]` array stored in column major order.
- `fn to_cols_array(self: &Self) -> [f64; 12]` - Creates a `[f64; 12]` array storing data in column major order.
- `fn from_cols_array_2d(m: &[[f64; 3]; 4]) -> Self` - Creates an affine transform from a `[[f64; 3]; 4]`
- `fn to_cols_array_2d(self: &Self) -> [[f64; 3]; 4]` - Creates a `[[f64; 3]; 4]` 3D array storing data in
- `fn from_cols_slice(slice: &[f64]) -> Self` - Creates an affine transform from the first 12 values in `slice`.
- `fn write_cols_to_slice(self: &Self, slice: & mut [f64])` - Writes the columns of `self` to the first 12 elements in `slice`.
- `fn from_scale(scale: DVec3) -> Self` - Creates an affine transform that changes scale.
- `fn from_quat(rotation: DQuat) -> Self` - Creates an affine transform from the given `rotation` quaternion.
- `fn from_axis_angle(axis: DVec3, angle: f64) -> Self` - Creates an affine transform containing a 3D rotation around a normalized
- `fn from_rotation_x(angle: f64) -> Self` - Creates an affine transform containing a 3D rotation around the x axis of
- `fn from_rotation_y(angle: f64) -> Self` - Creates an affine transform containing a 3D rotation around the y axis of
- `fn from_rotation_z(angle: f64) -> Self` - Creates an affine transform containing a 3D rotation around the z axis of
- `fn from_translation(translation: DVec3) -> Self` - Creates an affine transformation from the given 3D `translation`.
- `fn from_mat3(mat3: DMat3) -> Self` - Creates an affine transform from a 3x3 matrix (expressing scale, shear and
- `fn from_mat3_translation(mat3: DMat3, translation: DVec3) -> Self` - Creates an affine transform from a 3x3 matrix (expressing scale, shear and rotation)
- `fn from_scale_rotation_translation(scale: DVec3, rotation: DQuat, translation: DVec3) -> Self` - Creates an affine transform from the given 3D `scale`, `rotation` and
- `fn from_rotation_translation(rotation: DQuat, translation: DVec3) -> Self` - Creates an affine transform from the given 3D `rotation` and `translation`.
- `fn from_mat4(m: DMat4) -> Self` - The given `DMat4` must be an affine transform,
- `fn to_scale_rotation_translation(self: &Self) -> (DVec3, DQuat, DVec3)` - Extracts `scale`, `rotation` and `translation` from `self`.
- `fn look_to_lh(eye: DVec3, dir: DVec3, up: DVec3) -> Self` - Creates a left-handed view transform using a camera position, an up direction, and a facing
- `fn look_to_rh(eye: DVec3, dir: DVec3, up: DVec3) -> Self` - Creates a right-handed view transform using a camera position, an up direction, and a facing
- `fn look_at_lh(eye: DVec3, center: DVec3, up: DVec3) -> Self` - Creates a left-handed view transform using a camera position, an up direction, and a focal
- `fn look_at_rh(eye: DVec3, center: DVec3, up: DVec3) -> Self` - Creates a right-handed view transform using a camera position, an up direction, and a focal
- `fn transform_point3(self: &Self, rhs: DVec3) -> DVec3` - Transforms the given 3D points, applying shear, scale, rotation and translation.
- `fn transform_vector3(self: &Self, rhs: DVec3) -> DVec3` - Transforms the given 3D vector, applying shear, scale and rotation (but NOT
- `fn is_finite(self: &Self) -> bool` - Returns `true` if, and only if, all elements are finite.
- `fn is_nan(self: &Self) -> bool` - Returns `true` if any elements are `NaN`.
- `fn abs_diff_eq(self: &Self, rhs: Self, max_abs_diff: f64) -> bool` - Returns true if the absolute difference of all elements between `self` and `rhs`
- `fn inverse(self: &Self) -> Self` - Return the inverse of this transform.
- `fn as_affine3(self: &Self) -> crate::Affine3` - Casts all elements of `self` to `f32`.
- `fn as_affine3a(self: &Self) -> crate::Affine3A` - Casts all elements of `self` to `f32`.

**Traits:** Copy, Zeroable, Pod

**Trait Implementations:**

- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: Self)`
- **Mul**
  - `fn mul(self: Self, rhs: DMat4) -> <Self as >::Output`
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
- **Mul**
  - `fn mul(self: Self, rhs: &DMat4) -> DMat4`
- **RelativeEq**
  - `fn default_max_relative() -> <Self as >::Epsilon`
  - `fn relative_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon, max_relative: <Self as >::Epsilon) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: Self) -> Self`



