**glam > f32 > sse2 > quat**

# Module: f32::sse2::quat

## Contents

**Structs**

- [`Quat`](#quat) - A quaternion representing an orientation.

**Functions**

- [`quat`](#quat) - Creates a quaternion from `x`, `y`, `z` and `w` values.

---

## glam::f32::sse2::quat::Quat

*Struct*

A quaternion representing an orientation.

This quaternion is intended to be of unit length but may denormalize due to
floating point "error creep" which can occur when successive quaternion
operations are applied.

SIMD vector types are used for storage on supported platforms.

This type is 16 byte aligned.

**Tuple Struct**: `()`

**Methods:**

- `fn from_xyzw(x: f32, y: f32, z: f32, w: f32) -> Self` - Creates a new rotation quaternion.
- `fn from_array(a: [f32; 4]) -> Self` - Creates a rotation quaternion from an array.
- `fn from_vec4(v: Vec4) -> Self` - Creates a new rotation quaternion from a 4D vector.
- `fn from_slice(slice: &[f32]) -> Self` - Creates a rotation quaternion from a slice.
- `fn write_to_slice(self: Self, slice: & mut [f32])` - Writes the quaternion to an unaligned slice.
- `fn from_axis_angle(axis: Vec3, angle: f32) -> Self` - Create a quaternion for a normalized rotation `axis` and `angle` (in radians).
- `fn from_scaled_axis(v: Vec3) -> Self` - Create a quaternion that rotates `v.length()` radians around `v.normalize()`.
- `fn from_rotation_x(angle: f32) -> Self` - Creates a quaternion from the `angle` (in radians) around the x axis.
- `fn from_rotation_y(angle: f32) -> Self` - Creates a quaternion from the `angle` (in radians) around the y axis.
- `fn from_rotation_z(angle: f32) -> Self` - Creates a quaternion from the `angle` (in radians) around the z axis.
- `fn from_euler(euler: EulerRot, a: f32, b: f32, c: f32) -> Self` - Creates a quaternion from the given Euler rotation sequence and the angles (in radians).
- `fn from_rotation_axes(x_axis: Vec3, y_axis: Vec3, z_axis: Vec3) -> Self` - From the columns of a 3x3 rotation matrix.
- `fn from_mat3(mat: &Mat3) -> Self` - Creates a quaternion from a 3x3 rotation matrix.
- `fn from_mat3a(mat: &Mat3A) -> Self` - Creates a quaternion from a 3x3 SIMD aligned rotation matrix.
- `fn from_mat4(mat: &Mat4) -> Self` - Creates a quaternion from the upper 3x3 rotation matrix inside a homogeneous 4x4 matrix.
- `fn from_rotation_arc(from: Vec3, to: Vec3) -> Self` - Gets the minimal rotation for transforming `from` to `to`.  The rotation is in the
- `fn from_rotation_arc_colinear(from: Vec3, to: Vec3) -> Self` - Gets the minimal rotation for transforming `from` to either `to` or `-to`.  This means
- `fn from_rotation_arc_2d(from: Vec2, to: Vec2) -> Self` - Gets the minimal rotation for transforming `from` to `to`.  The resulting rotation is
- `fn look_to_lh(dir: Vec3, up: Vec3) -> Self` - Creates a quaterion rotation from a facing direction and an up direction.
- `fn look_to_rh(dir: Vec3, up: Vec3) -> Self` - Creates a quaterion rotation from facing direction and an up direction.
- `fn look_at_lh(eye: Vec3, center: Vec3, up: Vec3) -> Self` - Creates a quaternion rotation from a camera position, a focal point, and an up
- `fn look_at_rh(eye: Vec3, center: Vec3, up: Vec3) -> Self` - Creates a quaternion rotation using a camera position, an up direction, and a focal
- `fn to_axis_angle(self: Self) -> (Vec3, f32)` - Returns the rotation axis (normalized) and angle (in radians) of `self`.
- `fn to_scaled_axis(self: Self) -> Vec3` - Returns the rotation axis scaled by the rotation in radians.
- `fn to_euler(self: Self, order: EulerRot) -> (f32, f32, f32)` - Returns the rotation angles for the given euler rotation sequence.
- `fn to_array(self: &Self) -> [f32; 4]` - Converts `self` to `[x, y, z, w]`
- `fn xyz(self: Self) -> Vec3` - Returns the vector part of the quaternion.
- `fn conjugate(self: Self) -> Self` - Returns the quaternion conjugate of `self`. For a unit quaternion the
- `fn inverse(self: Self) -> Self` - Returns the inverse of a normalized quaternion.
- `fn dot(self: Self, rhs: Self) -> f32` - Computes the dot product of `self` and `rhs`. The dot product is
- `fn length(self: Self) -> f32` - Computes the length of `self`.
- `fn length_squared(self: Self) -> f32` - Computes the squared length of `self`.
- `fn length_recip(self: Self) -> f32` - Computes `1.0 / length()`.
- `fn normalize(self: Self) -> Self` - Returns `self` normalized to length 1.0.
- `fn is_finite(self: Self) -> bool` - Returns `true` if, and only if, all elements are finite.
- `fn is_nan(self: Self) -> bool` - Returns `true` if any elements are `NAN`.
- `fn is_normalized(self: Self) -> bool` - Returns whether `self` of length `1.0` or not.
- `fn is_near_identity(self: Self) -> bool` - Returns `true` if `self` represents a rotation near the identity.
- `fn angle_between(self: Self, rhs: Self) -> f32` - Returns the angle (in radians) for the minimal rotation between two quaternions
- `fn rotate_towards(self: Self, rhs: Self, max_angle: f32) -> Self` - Rotates towards `rhs` up to `max_angle` (in radians).
- `fn abs_diff_eq(self: Self, rhs: Self, max_abs_diff: f32) -> bool` - Returns true if the absolute difference of all elements between `self` and `rhs`
- `fn lerp(self: Self, end: Self, s: f32) -> Self` - Performs a linear interpolation between `self` and `rhs` based on
- `fn slerp(self: Self, end: Self, s: f32) -> Self` - Performs a spherical linear interpolation between `self` and `end`
- `fn slerp_long(self: Self, end: Self, s: f32) -> Self` - Performs a spherical linear interpolation between `self` and `end` based on the value `s`,
- `fn mul_vec3(self: Self, rhs: Vec3) -> Vec3` - Multiplies a quaternion and a 3D vector, returning the rotated vector.
- `fn mul_quat(self: Self, rhs: Self) -> Self` - Multiplies two quaternions. If they each represent a rotation, the result will
- `fn from_affine3(a: &crate::Affine3) -> Self` - Creates a quaternion from a 3x3 rotation matrix inside a 3D affine transform.
- `fn from_affine3a(a: &crate::Affine3A) -> Self` - Creates a quaternion from a 3x3 rotation matrix inside a 3D affine transform.
- `fn mul_vec3a(self: Self, rhs: Vec3A) -> Vec3A` - Multiplies a quaternion and a 3D vector, returning the rotated vector.
- `fn as_dquat(self: Self) -> DQuat`

**Traits:** Copy, Zeroable, Pod

**Trait Implementations:**

- **Mul**
  - `fn mul(self: Self, rhs: &Vec3) -> Vec3`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: Self)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: &Self)`
- **Mul**
  - `fn mul(self: Self, rhs: &f32) -> Self`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: f32)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: &Self)`
- **Mul**
  - `fn mul(self: Self, rhs: &Vec3A) -> Vec3A`
- **Sub**
  - `fn sub(self: Self, rhs: Self) -> Self` - Subtracts the `rhs` quaternion from `self`.
- **AsRef**
  - `fn as_ref(self: &Self) -> &[f32; 4]`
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
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: Self)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: &f32)`
- **Div**
  - `fn div(self: Self, rhs: &f32) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: Vec3) -> <Self as >::Output` - Multiplies a quaternion and a 3D vector, returning the rotated vector.
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: Self)`
- **PartialEq**
  - `fn eq(self: &Self, rhs: &Self) -> bool`
- **Mul**
  - `fn mul(self: Self, rhs: f32) -> Self` - Multiplies a quaternion by a scalar value.
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut fmt::Formatter) -> fmt::Result`
- **Mul**
  - `fn mul(self: Self, rhs: Vec3A) -> <Self as >::Output` - Multiplies a quaternion and a 3D vector, returning the rotated vector.
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: &Self)`
- **Sub**
  - `fn sub(self: Self, rhs: &Self) -> Self`
- **Neg**
  - `fn neg(self: Self) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: f32)`
- **AbsDiffEq**
  - `fn default_epsilon() -> <Self as >::Epsilon`
  - `fn abs_diff_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon) -> bool`
- **UlpsEq**
  - `fn default_max_ulps() -> u32`
  - `fn ulps_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon, max_ulps: u32) -> bool`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: &f32)`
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
  - `fn div(self: Self, rhs: f32) -> Self` - Divides a quaternion by a scalar value.
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## glam::f32::sse2::quat::quat

*Function*

Creates a quaternion from `x`, `y`, `z` and `w` values.

This should generally not be called manually unless you know what you are doing. Use
one of the other constructors instead such as `identity` or `from_axis_angle`.

```rust
fn quat(x: f32, y: f32, z: f32, w: f32) -> Quat
```



