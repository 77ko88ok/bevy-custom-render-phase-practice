**glam > f64 > dquat**

# Module: f64::dquat

## Contents

**Structs**

- [`DQuat`](#dquat) - A quaternion representing an orientation.

**Functions**

- [`dquat`](#dquat) - Creates a quaternion from `x`, `y`, `z` and `w` values.

---

## glam::f64::dquat::DQuat

*Struct*

A quaternion representing an orientation.

This quaternion is intended to be of unit length but may denormalize due to
floating point "error creep" which can occur when successive quaternion
operations are applied.

**Fields:**
- `x: f64`
- `y: f64`
- `z: f64`
- `w: f64`

**Methods:**

- `fn from_xyzw(x: f64, y: f64, z: f64, w: f64) -> Self` - Creates a new rotation quaternion.
- `fn from_array(a: [f64; 4]) -> Self` - Creates a rotation quaternion from an array.
- `fn from_vec4(v: DVec4) -> Self` - Creates a new rotation quaternion from a 4D vector.
- `fn from_slice(slice: &[f64]) -> Self` - Creates a rotation quaternion from a slice.
- `fn write_to_slice(self: Self, slice: & mut [f64])` - Writes the quaternion to an unaligned slice.
- `fn from_axis_angle(axis: DVec3, angle: f64) -> Self` - Create a quaternion for a normalized rotation `axis` and `angle` (in radians).
- `fn from_scaled_axis(v: DVec3) -> Self` - Create a quaternion that rotates `v.length()` radians around `v.normalize()`.
- `fn from_rotation_x(angle: f64) -> Self` - Creates a quaternion from the `angle` (in radians) around the x axis.
- `fn from_rotation_y(angle: f64) -> Self` - Creates a quaternion from the `angle` (in radians) around the y axis.
- `fn from_rotation_z(angle: f64) -> Self` - Creates a quaternion from the `angle` (in radians) around the z axis.
- `fn from_euler(euler: EulerRot, a: f64, b: f64, c: f64) -> Self` - Creates a quaternion from the given Euler rotation sequence and the angles (in radians).
- `fn from_rotation_axes(x_axis: DVec3, y_axis: DVec3, z_axis: DVec3) -> Self` - From the columns of a 3x3 rotation matrix.
- `fn from_mat3(mat: &DMat3) -> Self` - Creates a quaternion from a 3x3 rotation matrix.
- `fn from_mat4(mat: &DMat4) -> Self` - Creates a quaternion from the upper 3x3 rotation matrix inside a homogeneous 4x4 matrix.
- `fn from_rotation_arc(from: DVec3, to: DVec3) -> Self` - Gets the minimal rotation for transforming `from` to `to`.  The rotation is in the
- `fn from_rotation_arc_colinear(from: DVec3, to: DVec3) -> Self` - Gets the minimal rotation for transforming `from` to either `to` or `-to`.  This means
- `fn from_rotation_arc_2d(from: DVec2, to: DVec2) -> Self` - Gets the minimal rotation for transforming `from` to `to`.  The resulting rotation is
- `fn look_to_lh(dir: DVec3, up: DVec3) -> Self` - Creates a quaterion rotation from a facing direction and an up direction.
- `fn look_to_rh(dir: DVec3, up: DVec3) -> Self` - Creates a quaterion rotation from facing direction and an up direction.
- `fn look_at_lh(eye: DVec3, center: DVec3, up: DVec3) -> Self` - Creates a quaternion rotation from a camera position, a focal point, and an up
- `fn look_at_rh(eye: DVec3, center: DVec3, up: DVec3) -> Self` - Creates a quaternion rotation using a camera position, an up direction, and a focal
- `fn to_axis_angle(self: Self) -> (DVec3, f64)` - Returns the rotation axis (normalized) and angle (in radians) of `self`.
- `fn to_scaled_axis(self: Self) -> DVec3` - Returns the rotation axis scaled by the rotation in radians.
- `fn to_euler(self: Self, order: EulerRot) -> (f64, f64, f64)` - Returns the rotation angles for the given euler rotation sequence.
- `fn to_array(self: &Self) -> [f64; 4]` - Converts `self` to `[x, y, z, w]`
- `fn xyz(self: Self) -> DVec3` - Returns the vector part of the quaternion.
- `fn conjugate(self: Self) -> Self` - Returns the quaternion conjugate of `self`. For a unit quaternion the
- `fn inverse(self: Self) -> Self` - Returns the inverse of a normalized quaternion.
- `fn dot(self: Self, rhs: Self) -> f64` - Computes the dot product of `self` and `rhs`. The dot product is
- `fn length(self: Self) -> f64` - Computes the length of `self`.
- `fn length_squared(self: Self) -> f64` - Computes the squared length of `self`.
- `fn length_recip(self: Self) -> f64` - Computes `1.0 / length()`.
- `fn normalize(self: Self) -> Self` - Returns `self` normalized to length 1.0.
- `fn is_finite(self: Self) -> bool` - Returns `true` if, and only if, all elements are finite.
- `fn is_nan(self: Self) -> bool` - Returns `true` if any elements are `NAN`.
- `fn is_normalized(self: Self) -> bool` - Returns whether `self` of length `1.0` or not.
- `fn is_near_identity(self: Self) -> bool` - Returns `true` if `self` represents a rotation near the identity.
- `fn angle_between(self: Self, rhs: Self) -> f64` - Returns the angle (in radians) for the minimal rotation between two quaternions
- `fn rotate_towards(self: Self, rhs: Self, max_angle: f64) -> Self` - Rotates towards `rhs` up to `max_angle` (in radians).
- `fn abs_diff_eq(self: Self, rhs: Self, max_abs_diff: f64) -> bool` - Returns true if the absolute difference of all elements between `self` and `rhs`
- `fn lerp(self: Self, end: Self, s: f64) -> Self` - Performs a linear interpolation between `self` and `rhs` based on
- `fn slerp(self: Self, end: Self, s: f64) -> Self` - Performs a spherical linear interpolation between `self` and `end`
- `fn slerp_long(self: Self, end: Self, s: f64) -> Self` - Performs a spherical linear interpolation between `self` and `end` based on the value `s`,
- `fn mul_vec3(self: Self, rhs: DVec3) -> DVec3` - Multiplies a quaternion and a 3D vector, returning the rotated vector.
- `fn mul_quat(self: Self, rhs: Self) -> Self` - Multiplies two quaternions. If they each represent a rotation, the result will
- `fn from_affine3(a: &crate::DAffine3) -> Self` - Creates a quaternion from a 3x3 rotation matrix inside a 3D affine transform.
- `fn as_quat(self: Self) -> Quat`

**Traits:** Zeroable, Pod, Copy

**Trait Implementations:**

- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: Self)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: &f64)`
- **Div**
  - `fn div(self: Self, rhs: &f64) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: Self)`
- **PartialEq**
  - `fn eq(self: &Self, rhs: &Self) -> bool`
- **Mul**
  - `fn mul(self: Self, rhs: f64) -> Self` - Multiplies a quaternion by a scalar value.
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut fmt::Formatter) -> fmt::Result`
- **Mul**
  - `fn mul(self: Self, rhs: DVec3) -> <Self as >::Output` - Multiplies a quaternion and a 3D vector, returning the rotated vector.
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: &Self)`
- **Sub**
  - `fn sub(self: Self, rhs: &Self) -> Self`
- **Neg**
  - `fn neg(self: Self) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: f64)`
- **AbsDiffEq**
  - `fn default_epsilon() -> <Self as >::Epsilon`
  - `fn abs_diff_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon) -> bool`
- **UlpsEq**
  - `fn default_max_ulps() -> u32`
  - `fn ulps_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon, max_ulps: u32) -> bool`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: &f64)`
- **Mul**
  - `fn mul(self: Self, rhs: &Self) -> Self`
- **Add**
  - `fn add(self: Self, rhs: Self) -> Self` - Adds two quaternions.
- **Default**
  - `fn default() -> Self`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **Product**
  - `fn product<I>(iter: I) -> Self`
- **Div**
  - `fn div(self: Self, rhs: f64) -> Self` - Divides a quaternion by a scalar value.
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: Self)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: &Self)`
- **Mul**
  - `fn mul(self: Self, rhs: &f64) -> Self`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: f64)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: &Self)`
- **Mul**
  - `fn mul(self: Self, rhs: &DVec3) -> DVec3`
- **Sub**
  - `fn sub(self: Self, rhs: Self) -> Self` - Subtracts the `rhs` quaternion from `self`.
- **AsRef**
  - `fn as_ref(self: &Self) -> &[f64; 4]`
- **Product**
  - `fn product<I>(iter: I) -> Self`
- **RelativeEq**
  - `fn default_max_relative() -> <Self as >::Epsilon`
  - `fn relative_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon, max_relative: <Self as >::Epsilon) -> bool`
- **Mul**
  - `fn mul(self: Self, rhs: Self) -> Self` - Multiplies two quaternions. If they each represent a rotation, the result will
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Add**
  - `fn add(self: Self, rhs: &Self) -> Self`



## glam::f64::dquat::dquat

*Function*

Creates a quaternion from `x`, `y`, `z` and `w` values.

This should generally not be called manually unless you know what you are doing. Use
one of the other constructors instead such as `identity` or `from_axis_angle`.

```rust
fn dquat(x: f64, y: f64, z: f64, w: f64) -> DQuat
```



