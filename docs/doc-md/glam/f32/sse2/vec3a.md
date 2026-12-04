**glam > f32 > sse2 > vec3a**

# Module: f32::sse2::vec3a

## Contents

**Structs**

- [`Vec3A`](#vec3a) - A 3-dimensional vector.

**Functions**

- [`vec3a`](#vec3a) - Creates a 3-dimensional vector.

---

## glam::f32::sse2::vec3a::Vec3A

*Struct*

A 3-dimensional vector.

SIMD vector types are used for storage on supported platforms for better
performance than the [`Vec3`] type.

It is possible to convert between [`Vec3`] and [`Vec3A`] types using [`From`]
or [`Into`] trait implementations.

This type is 16 byte aligned.

**Tuple Struct**: `()`

**Methods:**

- `fn new(x: f32, y: f32, z: f32) -> Self` - Creates a new vector.
- `fn splat(v: f32) -> Self` - Creates a vector with all elements set to `v`.
- `fn map<F>(self: Self, f: F) -> Self` - Returns a vector containing each element of `self` modified by a mapping function `f`.
- `fn select(mask: BVec3A, if_true: Self, if_false: Self) -> Self` - Creates a vector from the elements in `if_true` and `if_false`, selecting which to use
- `fn from_array(a: [f32; 3]) -> Self` - Creates a new vector from an array.
- `fn to_array(self: &Self) -> [f32; 3]` - Converts `self` to `[x, y, z]`
- `fn from_slice(slice: &[f32]) -> Self` - Creates a vector from the first 3 values in `slice`.
- `fn write_to_slice(self: Self, slice: & mut [f32])` - Writes the elements of `self` to the first 3 elements in `slice`.
- `fn from_vec4(v: Vec4) -> Self` - Creates a [`Vec3A`] from the `x`, `y` and `z` elements of `self` discarding `w`.
- `fn extend(self: Self, w: f32) -> Vec4` - Creates a 4D vector from `self` and the given `w` value.
- `fn truncate(self: Self) -> Vec2` - Creates a 2D vector from the `x` and `y` elements of `self`, discarding `z`.
- `fn from_homogeneous(v: Vec4) -> Self` - Projects a homogeneous coordinate to 3D space by performing perspective divide.
- `fn to_homogeneous(self: Self) -> Vec4` - Creates a homogeneous coordinate from `self`, equivalent to `self.extend(1.0)`.
- `fn to_vec3(self: Self) -> Vec3`
- `fn with_x(self: Self, x: f32) -> Self` - Creates a 3D vector from `self` with the given value of `x`.
- `fn with_y(self: Self, y: f32) -> Self` - Creates a 3D vector from `self` with the given value of `y`.
- `fn with_z(self: Self, z: f32) -> Self` - Creates a 3D vector from `self` with the given value of `z`.
- `fn dot(self: Self, rhs: Self) -> f32` - Computes the dot product of `self` and `rhs`.
- `fn dot_into_vec(self: Self, rhs: Self) -> Self` - Returns a vector where every component is the dot product of `self` and `rhs`.
- `fn cross(self: Self, rhs: Self) -> Self` - Computes the cross product of `self` and `rhs`.
- `fn min(self: Self, rhs: Self) -> Self` - Returns a vector containing the minimum values for each element of `self` and `rhs`.
- `fn max(self: Self, rhs: Self) -> Self` - Returns a vector containing the maximum values for each element of `self` and `rhs`.
- `fn clamp(self: Self, min: Self, max: Self) -> Self` - Component-wise clamping of values, similar to [`f32::clamp`].
- `fn min_element(self: Self) -> f32` - Returns the horizontal minimum of `self`.
- `fn max_element(self: Self) -> f32` - Returns the horizontal maximum of `self`.
- `fn min_position(self: Self) -> usize` - Returns the index of the first minimum element of `self`.
- `fn max_position(self: Self) -> usize` - Returns the index of the first maximum element of `self`.
- `fn element_sum(self: Self) -> f32` - Returns the sum of all elements of `self`.
- `fn element_product(self: Self) -> f32` - Returns the product of all elements of `self`.
- `fn cmpeq(self: Self, rhs: Self) -> BVec3A` - Returns a vector mask containing the result of a `==` comparison for each element of
- `fn cmpne(self: Self, rhs: Self) -> BVec3A` - Returns a vector mask containing the result of a `!=` comparison for each element of
- `fn cmpge(self: Self, rhs: Self) -> BVec3A` - Returns a vector mask containing the result of a `>=` comparison for each element of
- `fn cmpgt(self: Self, rhs: Self) -> BVec3A` - Returns a vector mask containing the result of a `>` comparison for each element of
- `fn cmple(self: Self, rhs: Self) -> BVec3A` - Returns a vector mask containing the result of a `<=` comparison for each element of
- `fn cmplt(self: Self, rhs: Self) -> BVec3A` - Returns a vector mask containing the result of a `<` comparison for each element of
- `fn abs(self: Self) -> Self` - Returns a vector containing the absolute value of each element of `self`.
- `fn signum(self: Self) -> Self` - Returns a vector with elements representing the sign of `self`.
- `fn copysign(self: Self, rhs: Self) -> Self` - Returns a vector with signs of `rhs` and the magnitudes of `self`.
- `fn is_negative_bitmask(self: Self) -> u32` - Returns a bitmask with the lowest 3 bits set to the sign bits from the elements of `self`.
- `fn is_negative_mask(self: Self) -> BVec3A` - Returns a mask indicating which components are negative.
- `fn is_finite(self: Self) -> bool` - Returns `true` if, and only if, all elements are finite.  If any element is either
- `fn is_finite_mask(self: Self) -> BVec3A` - Performs `is_finite` on each element of self, returning a vector mask of the results.
- `fn is_nan(self: Self) -> bool` - Returns `true` if any elements are `NaN`.
- `fn is_nan_mask(self: Self) -> BVec3A` - Performs `is_nan` on each element of self, returning a vector mask of the results.
- `fn length(self: Self) -> f32` - Computes the length of `self`.
- `fn length_squared(self: Self) -> f32` - Computes the squared length of `self`.
- `fn length_recip(self: Self) -> f32` - Computes `1.0 / length()`.
- `fn distance(self: Self, rhs: Self) -> f32` - Computes the Euclidean distance between two points in space.
- `fn distance_squared(self: Self, rhs: Self) -> f32` - Compute the squared euclidean distance between two points in space.
- `fn div_euclid(self: Self, rhs: Self) -> Self` - Returns the element-wise quotient of [Euclidean division] of `self` by `rhs`.
- `fn rem_euclid(self: Self, rhs: Self) -> Self` - Returns the element-wise remainder of [Euclidean division] of `self` by `rhs`.
- `fn normalize(self: Self) -> Self` - Returns `self` normalized to length 1.0.
- `fn try_normalize(self: Self) -> Option<Self>` - Returns `self` normalized to length 1.0 if possible, else returns `None`.
- `fn normalize_or(self: Self, fallback: Self) -> Self` - Returns `self` normalized to length 1.0 if possible, else returns a
- `fn normalize_or_zero(self: Self) -> Self` - Returns `self` normalized to length 1.0 if possible, else returns zero.
- `fn normalize_and_length(self: Self) -> (Self, f32)` - Returns `self` normalized to length 1.0 and the length of `self`.
- `fn is_normalized(self: Self) -> bool` - Returns whether `self` is length `1.0` or not.
- `fn project_onto(self: Self, rhs: Self) -> Self` - Returns the vector projection of `self` onto `rhs`.
- `fn reject_from(self: Self, rhs: Self) -> Self` - Returns the vector rejection of `self` from `rhs`.
- `fn project_onto_normalized(self: Self, rhs: Self) -> Self` - Returns the vector projection of `self` onto `rhs`.
- `fn reject_from_normalized(self: Self, rhs: Self) -> Self` - Returns the vector rejection of `self` from `rhs`.
- `fn round(self: Self) -> Self` - Returns a vector containing the nearest integer to a number for each element of `self`.
- `fn floor(self: Self) -> Self` - Returns a vector containing the largest integer less than or equal to a number for each
- `fn ceil(self: Self) -> Self` - Returns a vector containing the smallest integer greater than or equal to a number for
- `fn trunc(self: Self) -> Self` - Returns a vector containing the integer part each element of `self`. This means numbers are
- `fn step(self: Self, rhs: Self) -> Self` - Returns a vector containing `0.0` if `rhs < self` and 1.0 otherwise.
- `fn smoothstep(self: Self, edge0: Self, edge1: Self) -> Self` - Performs Hermite interpolation between `0.0` and `1.0` using `x` normalized to `[edge0, edge1]`.
- `fn saturate(self: Self) -> Self` - Returns a vector containing all elements of `self` clamped to the range of `[0, 1]`.
- `fn fract(self: Self) -> Self` - Returns a vector containing the fractional part of the vector as `self - self.trunc()`.
- `fn fract_gl(self: Self) -> Self` - Returns a vector containing the fractional part of the vector as `self - self.floor()`.
- `fn exp(self: Self) -> Self` - Returns a vector containing `e^self` (the exponential function) for each element of
- `fn exp2(self: Self) -> Self` - Returns a vector containing `2^self` for each element of `self`.
- `fn ln(self: Self) -> Self` - Returns a vector containing the natural logarithm for each element of `self`.
- `fn log2(self: Self) -> Self` - Returns a vector containing the base 2 logarithm for each element of `self`.
- `fn powf(self: Self, n: f32) -> Self` - Returns a vector containing each element of `self` raised to the power of `n`.
- `fn sqrt(self: Self) -> Self` - Returns a vector containing the square root for each element of `self`.
- `fn cos(self: Self) -> Self` - Returns a vector containing the cosine for each element of `self`.
- `fn sin(self: Self) -> Self` - Returns a vector containing the sine for each element of `self`.
- `fn sin_cos(self: Self) -> (Self, Self)` - Returns a tuple of two vectors containing the sine and cosine for each element of `self`.
- `fn recip(self: Self) -> Self` - Returns a vector containing the reciprocal `1.0/n` of each element of `self`.
- `fn lerp(self: Self, rhs: Self, s: f32) -> Self` - Performs a linear interpolation between `self` and `rhs` based on the value `s`, using the
- `fn lerp_monotonic(self: Self, rhs: Self, s: f32) -> Self` - Performs a linear interpolation between `self` and `rhs` based on the value `s`, using the
- `fn move_towards(self: Self, rhs: Self, d: f32) -> Self` - Moves towards `rhs` based on the value `d`.
- `fn midpoint(self: Self, rhs: Self) -> Self` - Calculates the midpoint between `self` and `rhs`.
- `fn abs_diff_eq(self: Self, rhs: Self, max_abs_diff: f32) -> bool` - Returns true if the absolute difference of all elements between `self` and `rhs` is
- `fn clamp_length(self: Self, min: f32, max: f32) -> Self` - Returns a vector with a length no less than `min` and no more than `max`.
- `fn clamp_length_max(self: Self, max: f32) -> Self` - Returns a vector with a length no more than `max`.
- `fn clamp_length_min(self: Self, min: f32) -> Self` - Returns a vector with a length no less than `min`.
- `fn mul_add(self: Self, a: Self, b: Self) -> Self` - Fused multiply-add. Computes `(self * a) + b` element-wise with only one rounding
- `fn reflect(self: Self, normal: Self) -> Self` - Returns the reflection vector for a given incident vector `self` and surface normal
- `fn refract(self: Self, normal: Self, eta: f32) -> Self` - Returns the refraction direction for a given incident vector `self`, surface normal
- `fn angle_between(self: Self, rhs: Self) -> f32` - Returns the angle (in radians) between two vectors in the range `[0, +π]`.
- `fn angle_to(self: Self, rhs: Self, axis: Self) -> f32` - Returns the signed angle (in radians) from `self` to `rhs` around `axis`
- `fn rotate_x(self: Self, angle: f32) -> Self` - Rotates around the x axis by `angle` (in radians).
- `fn rotate_y(self: Self, angle: f32) -> Self` - Rotates around the y axis by `angle` (in radians).
- `fn rotate_z(self: Self, angle: f32) -> Self` - Rotates around the z axis by `angle` (in radians).
- `fn rotate_axis(self: Self, axis: Self, angle: f32) -> Self` - Rotates around `axis` by `angle` (in radians).
- `fn rotate_towards(self: Self, rhs: Self, max_angle: f32) -> Self` - Rotates towards `rhs` up to `max_angle` (in radians).
- `fn any_orthogonal_vector(self: Self) -> Self` - Returns some vector that is orthogonal to the given one.
- `fn any_orthonormal_vector(self: Self) -> Self` - Returns any unit vector that is orthogonal to the given one.
- `fn any_orthonormal_pair(self: Self) -> (Self, Self)` - Given a unit vector return two other vectors that together form a right-handed orthonormal
- `fn slerp(self: Self, rhs: Self, s: f32) -> Self` - Performs a spherical linear interpolation between `self` and `rhs` based on the value `s`.
- `fn as_dvec3(self: Self) -> crate::DVec3` - Casts all elements of `self` to `f64`.
- `fn as_i8vec3(self: Self) -> crate::I8Vec3` - Casts all elements of `self` to `i8`.
- `fn as_u8vec3(self: Self) -> crate::U8Vec3` - Casts all elements of `self` to `u8`.
- `fn as_i16vec3(self: Self) -> crate::I16Vec3` - Casts all elements of `self` to `i16`.
- `fn as_u16vec3(self: Self) -> crate::U16Vec3` - Casts all elements of `self` to `u16`.
- `fn as_ivec3(self: Self) -> crate::IVec3` - Casts all elements of `self` to `i32`.
- `fn as_uvec3(self: Self) -> crate::UVec3` - Casts all elements of `self` to `u32`.
- `fn as_i64vec3(self: Self) -> crate::I64Vec3` - Casts all elements of `self` to `i64`.
- `fn as_u64vec3(self: Self) -> crate::U64Vec3` - Casts all elements of `self` to `u64`.

**Traits:** Copy, Zeroable, Pod

**Trait Implementations:**

- **Rem**
  - `fn rem(self: Self, rhs: Self) -> Self`
- **From**
  - `fn from(v: BVec3) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: f32)`
- **Mul**
  - `fn mul(self: Self, rhs: f32) -> Self`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: &Self)`
- **Sub**
  - `fn sub(self: Self, rhs: &f32) -> Self`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: Self)`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: &f32)`
- **From**
  - `fn from(t: __m128) -> Self`
- **From**
  - `fn from(t: (f32, f32, f32)) -> Self`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: Self)`
- **Mul**
  - `fn mul(self: Self, rhs: &Self) -> Self`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **Sub**
  - `fn sub(self: Self, rhs: Self) -> Self`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: &f32)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: f32)`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **Product**
  - `fn product<I>(iter: I) -> Self`
- **Div**
  - `fn div(self: Self, rhs: f32) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: &Self)`
- **Add**
  - `fn add(self: Self, rhs: &f32) -> Self`
- **Rem**
  - `fn rem(self: Self, rhs: f32) -> Self`
- **RelativeEq**
  - `fn default_max_relative() -> <Self as >::Epsilon`
  - `fn relative_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon, max_relative: <Self as >::Epsilon) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, rhs: &Self) -> bool`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: Self)`
- **Div**
  - `fn div(self: Self, rhs: &Self) -> Self`
- **Add**
  - `fn add(self: Self, rhs: Self) -> Self`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: &f32)`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: usize) -> & mut <Self as >::Output`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: f32)`
- **Rem**
  - `fn rem(self: Self, rhs: &Self) -> Self`
- **From**
  - `fn from((v, z): (Vec2, f32)) -> Self`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: &Self)`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: f32)`
- **Mul**
  - `fn mul(self: Self, rhs: &f32) -> Self`
- **Sub**
  - `fn sub(self: Self, rhs: f32) -> Self`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut [f32; 3]`
- **Product**
  - `fn product<I>(iter: I) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: Self)`
- **From**
  - `fn from(v: Vec3) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: Self) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: &f32)`
- **Sub**
  - `fn sub(self: Self, rhs: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: &Self)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: f32)`
- **Neg**
  - `fn neg(self: Self) -> Self`
- **Div**
  - `fn div(self: Self, rhs: &f32) -> Self`
- **Index**
  - `fn index(self: &Self, index: usize) -> &<Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut fmt::Formatter) -> fmt::Result`
- **Add**
  - `fn add(self: Self, rhs: f32) -> Self`
- **From**
  - `fn from(a: [f32; 3]) -> Self`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: &Self)`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **From**
  - `fn from(v: BVec3A) -> Self`
- **AbsDiffEq**
  - `fn default_epsilon() -> <Self as >::Epsilon`
  - `fn abs_diff_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon) -> bool`
- **Rem**
  - `fn rem(self: Self, rhs: &f32) -> Self`
- **UlpsEq**
  - `fn default_max_ulps() -> u32`
  - `fn ulps_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon, max_ulps: u32) -> bool`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: Self)`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Div**
  - `fn div(self: Self, rhs: Self) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: &f32)`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[f32; 3]`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **Add**
  - `fn add(self: Self, rhs: &Self) -> Self`
- **Vec3Swizzles**
  - `fn xx(self: Self) -> Vec2`
  - `fn xy(self: Self) -> Vec2`
  - `fn with_xy(self: Self, rhs: Vec2) -> Self`
  - `fn xz(self: Self) -> Vec2`
  - `fn with_xz(self: Self, rhs: Vec2) -> Self`
  - `fn yx(self: Self) -> Vec2`
  - `fn with_yx(self: Self, rhs: Vec2) -> Self`
  - `fn yy(self: Self) -> Vec2`
  - `fn yz(self: Self) -> Vec2`
  - `fn with_yz(self: Self, rhs: Vec2) -> Self`
  - `fn zx(self: Self) -> Vec2`
  - `fn with_zx(self: Self, rhs: Vec2) -> Self`
  - `fn zy(self: Self) -> Vec2`
  - `fn with_zy(self: Self, rhs: Vec2) -> Self`
  - `fn zz(self: Self) -> Vec2`
  - `fn xxx(self: Self) -> Self`
  - `fn xxy(self: Self) -> Self`
  - `fn xxz(self: Self) -> Self`
  - `fn xyx(self: Self) -> Self`
  - `fn xyy(self: Self) -> Self`
  - `fn xzx(self: Self) -> Self`
  - `fn xzy(self: Self) -> Self`
  - `fn xzz(self: Self) -> Self`
  - `fn yxx(self: Self) -> Self`
  - `fn yxy(self: Self) -> Self`
  - `fn yxz(self: Self) -> Self`
  - `fn yyx(self: Self) -> Self`
  - `fn yyy(self: Self) -> Self`
  - `fn yyz(self: Self) -> Self`
  - `fn yzx(self: Self) -> Self`
  - `fn yzy(self: Self) -> Self`
  - `fn yzz(self: Self) -> Self`
  - `fn zxx(self: Self) -> Self`
  - `fn zxy(self: Self) -> Self`
  - `fn zxz(self: Self) -> Self`
  - `fn zyx(self: Self) -> Self`
  - `fn zyy(self: Self) -> Self`
  - `fn zyz(self: Self) -> Self`
  - `fn zzx(self: Self) -> Self`
  - `fn zzy(self: Self) -> Self`
  - `fn zzz(self: Self) -> Self`
  - `fn xxxx(self: Self) -> Vec4`
  - `fn xxxy(self: Self) -> Vec4`
  - `fn xxxz(self: Self) -> Vec4`
  - `fn xxyx(self: Self) -> Vec4`
  - `fn xxyy(self: Self) -> Vec4`
  - `fn xxyz(self: Self) -> Vec4`
  - `fn xxzx(self: Self) -> Vec4`
  - `fn xxzy(self: Self) -> Vec4`
  - `fn xxzz(self: Self) -> Vec4`
  - `fn xyxx(self: Self) -> Vec4`
  - `fn xyxy(self: Self) -> Vec4`
  - `fn xyxz(self: Self) -> Vec4`
  - `fn xyyx(self: Self) -> Vec4`
  - `fn xyyy(self: Self) -> Vec4`
  - `fn xyyz(self: Self) -> Vec4`
  - `fn xyzx(self: Self) -> Vec4`
  - `fn xyzy(self: Self) -> Vec4`
  - `fn xyzz(self: Self) -> Vec4`
  - `fn xzxx(self: Self) -> Vec4`
  - `fn xzxy(self: Self) -> Vec4`
  - `fn xzxz(self: Self) -> Vec4`
  - `fn xzyx(self: Self) -> Vec4`
  - `fn xzyy(self: Self) -> Vec4`
  - `fn xzyz(self: Self) -> Vec4`
  - `fn xzzx(self: Self) -> Vec4`
  - `fn xzzy(self: Self) -> Vec4`
  - `fn xzzz(self: Self) -> Vec4`
  - `fn yxxx(self: Self) -> Vec4`
  - `fn yxxy(self: Self) -> Vec4`
  - `fn yxxz(self: Self) -> Vec4`
  - `fn yxyx(self: Self) -> Vec4`
  - `fn yxyy(self: Self) -> Vec4`
  - `fn yxyz(self: Self) -> Vec4`
  - `fn yxzx(self: Self) -> Vec4`
  - `fn yxzy(self: Self) -> Vec4`
  - `fn yxzz(self: Self) -> Vec4`
  - `fn yyxx(self: Self) -> Vec4`
  - `fn yyxy(self: Self) -> Vec4`
  - `fn yyxz(self: Self) -> Vec4`
  - `fn yyyx(self: Self) -> Vec4`
  - `fn yyyy(self: Self) -> Vec4`
  - `fn yyyz(self: Self) -> Vec4`
  - `fn yyzx(self: Self) -> Vec4`
  - `fn yyzy(self: Self) -> Vec4`
  - `fn yyzz(self: Self) -> Vec4`
  - `fn yzxx(self: Self) -> Vec4`
  - `fn yzxy(self: Self) -> Vec4`
  - `fn yzxz(self: Self) -> Vec4`
  - `fn yzyx(self: Self) -> Vec4`
  - `fn yzyy(self: Self) -> Vec4`
  - `fn yzyz(self: Self) -> Vec4`
  - `fn yzzx(self: Self) -> Vec4`
  - `fn yzzy(self: Self) -> Vec4`
  - `fn yzzz(self: Self) -> Vec4`
  - `fn zxxx(self: Self) -> Vec4`
  - `fn zxxy(self: Self) -> Vec4`
  - `fn zxxz(self: Self) -> Vec4`
  - `fn zxyx(self: Self) -> Vec4`
  - `fn zxyy(self: Self) -> Vec4`
  - `fn zxyz(self: Self) -> Vec4`
  - `fn zxzx(self: Self) -> Vec4`
  - `fn zxzy(self: Self) -> Vec4`
  - `fn zxzz(self: Self) -> Vec4`
  - `fn zyxx(self: Self) -> Vec4`
  - `fn zyxy(self: Self) -> Vec4`
  - `fn zyxz(self: Self) -> Vec4`
  - `fn zyyx(self: Self) -> Vec4`
  - `fn zyyy(self: Self) -> Vec4`
  - `fn zyyz(self: Self) -> Vec4`
  - `fn zyzx(self: Self) -> Vec4`
  - `fn zyzy(self: Self) -> Vec4`
  - `fn zyzz(self: Self) -> Vec4`
  - `fn zzxx(self: Self) -> Vec4`
  - `fn zzxy(self: Self) -> Vec4`
  - `fn zzxz(self: Self) -> Vec4`
  - `fn zzyx(self: Self) -> Vec4`
  - `fn zzyy(self: Self) -> Vec4`
  - `fn zzyz(self: Self) -> Vec4`
  - `fn zzzx(self: Self) -> Vec4`
  - `fn zzzy(self: Self) -> Vec4`
  - `fn zzzz(self: Self) -> Vec4`



## glam::f32::sse2::vec3a::vec3a

*Function*

Creates a 3-dimensional vector.

```rust
fn vec3a(x: f32, y: f32, z: f32) -> Vec3A
```



