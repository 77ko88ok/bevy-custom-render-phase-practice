**glam > f64 > dvec3**

# Module: f64::dvec3

## Contents

**Structs**

- [`DVec3`](#dvec3) - A 3-dimensional vector.

**Functions**

- [`dvec3`](#dvec3) - Creates a 3-dimensional vector.

---

## glam::f64::dvec3::DVec3

*Struct*

A 3-dimensional vector.

**Fields:**
- `x: f64`
- `y: f64`
- `z: f64`

**Methods:**

- `fn new(x: f64, y: f64, z: f64) -> Self` - Creates a new vector.
- `fn splat(v: f64) -> Self` - Creates a vector with all elements set to `v`.
- `fn map<F>(self: Self, f: F) -> Self` - Returns a vector containing each element of `self` modified by a mapping function `f`.
- `fn select(mask: BVec3, if_true: Self, if_false: Self) -> Self` - Creates a vector from the elements in `if_true` and `if_false`, selecting which to use
- `fn from_array(a: [f64; 3]) -> Self` - Creates a new vector from an array.
- `fn to_array(self: &Self) -> [f64; 3]` - Converts `self` to `[x, y, z]`
- `fn from_slice(slice: &[f64]) -> Self` - Creates a vector from the first 3 values in `slice`.
- `fn write_to_slice(self: Self, slice: & mut [f64])` - Writes the elements of `self` to the first 3 elements in `slice`.
- `fn extend(self: Self, w: f64) -> DVec4` - Creates a 4D vector from `self` and the given `w` value.
- `fn truncate(self: Self) -> DVec2` - Creates a 2D vector from the `x` and `y` elements of `self`, discarding `z`.
- `fn from_homogeneous(v: DVec4) -> Self` - Projects a homogeneous coordinate to 3D space by performing perspective divide.
- `fn to_homogeneous(self: Self) -> DVec4` - Creates a homogeneous coordinate from `self`, equivalent to `self.extend(1.0)`.
- `fn with_x(self: Self, x: f64) -> Self` - Creates a 3D vector from `self` with the given value of `x`.
- `fn with_y(self: Self, y: f64) -> Self` - Creates a 3D vector from `self` with the given value of `y`.
- `fn with_z(self: Self, z: f64) -> Self` - Creates a 3D vector from `self` with the given value of `z`.
- `fn dot(self: Self, rhs: Self) -> f64` - Computes the dot product of `self` and `rhs`.
- `fn dot_into_vec(self: Self, rhs: Self) -> Self` - Returns a vector where every component is the dot product of `self` and `rhs`.
- `fn cross(self: Self, rhs: Self) -> Self` - Computes the cross product of `self` and `rhs`.
- `fn min(self: Self, rhs: Self) -> Self` - Returns a vector containing the minimum values for each element of `self` and `rhs`.
- `fn max(self: Self, rhs: Self) -> Self` - Returns a vector containing the maximum values for each element of `self` and `rhs`.
- `fn clamp(self: Self, min: Self, max: Self) -> Self` - Component-wise clamping of values, similar to [`f64::clamp`].
- `fn min_element(self: Self) -> f64` - Returns the horizontal minimum of `self`.
- `fn max_element(self: Self) -> f64` - Returns the horizontal maximum of `self`.
- `fn min_position(self: Self) -> usize` - Returns the index of the first minimum element of `self`.
- `fn max_position(self: Self) -> usize` - Returns the index of the first maximum element of `self`.
- `fn element_sum(self: Self) -> f64` - Returns the sum of all elements of `self`.
- `fn element_product(self: Self) -> f64` - Returns the product of all elements of `self`.
- `fn cmpeq(self: Self, rhs: Self) -> BVec3` - Returns a vector mask containing the result of a `==` comparison for each element of
- `fn cmpne(self: Self, rhs: Self) -> BVec3` - Returns a vector mask containing the result of a `!=` comparison for each element of
- `fn cmpge(self: Self, rhs: Self) -> BVec3` - Returns a vector mask containing the result of a `>=` comparison for each element of
- `fn cmpgt(self: Self, rhs: Self) -> BVec3` - Returns a vector mask containing the result of a `>` comparison for each element of
- `fn cmple(self: Self, rhs: Self) -> BVec3` - Returns a vector mask containing the result of a `<=` comparison for each element of
- `fn cmplt(self: Self, rhs: Self) -> BVec3` - Returns a vector mask containing the result of a `<` comparison for each element of
- `fn abs(self: Self) -> Self` - Returns a vector containing the absolute value of each element of `self`.
- `fn signum(self: Self) -> Self` - Returns a vector with elements representing the sign of `self`.
- `fn copysign(self: Self, rhs: Self) -> Self` - Returns a vector with signs of `rhs` and the magnitudes of `self`.
- `fn is_negative_bitmask(self: Self) -> u32` - Returns a bitmask with the lowest 3 bits set to the sign bits from the elements of `self`.
- `fn is_negative_mask(self: Self) -> BVec3` - Returns a mask indicating which components are negative.
- `fn is_finite(self: Self) -> bool` - Returns `true` if, and only if, all elements are finite.  If any element is either
- `fn is_finite_mask(self: Self) -> BVec3` - Performs `is_finite` on each element of self, returning a vector mask of the results.
- `fn is_nan(self: Self) -> bool` - Returns `true` if any elements are `NaN`.
- `fn is_nan_mask(self: Self) -> BVec3` - Performs `is_nan` on each element of self, returning a vector mask of the results.
- `fn length(self: Self) -> f64` - Computes the length of `self`.
- `fn length_squared(self: Self) -> f64` - Computes the squared length of `self`.
- `fn length_recip(self: Self) -> f64` - Computes `1.0 / length()`.
- `fn distance(self: Self, rhs: Self) -> f64` - Computes the Euclidean distance between two points in space.
- `fn distance_squared(self: Self, rhs: Self) -> f64` - Compute the squared euclidean distance between two points in space.
- `fn div_euclid(self: Self, rhs: Self) -> Self` - Returns the element-wise quotient of [Euclidean division] of `self` by `rhs`.
- `fn rem_euclid(self: Self, rhs: Self) -> Self` - Returns the element-wise remainder of [Euclidean division] of `self` by `rhs`.
- `fn normalize(self: Self) -> Self` - Returns `self` normalized to length 1.0.
- `fn try_normalize(self: Self) -> Option<Self>` - Returns `self` normalized to length 1.0 if possible, else returns `None`.
- `fn normalize_or(self: Self, fallback: Self) -> Self` - Returns `self` normalized to length 1.0 if possible, else returns a
- `fn normalize_or_zero(self: Self) -> Self` - Returns `self` normalized to length 1.0 if possible, else returns zero.
- `fn normalize_and_length(self: Self) -> (Self, f64)` - Returns `self` normalized to length 1.0 and the length of `self`.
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
- `fn powf(self: Self, n: f64) -> Self` - Returns a vector containing each element of `self` raised to the power of `n`.
- `fn sqrt(self: Self) -> Self` - Returns a vector containing the square root for each element of `self`.
- `fn cos(self: Self) -> Self` - Returns a vector containing the cosine for each element of `self`.
- `fn sin(self: Self) -> Self` - Returns a vector containing the sine for each element of `self`.
- `fn sin_cos(self: Self) -> (Self, Self)` - Returns a tuple of two vectors containing the sine and cosine for each element of `self`.
- `fn recip(self: Self) -> Self` - Returns a vector containing the reciprocal `1.0/n` of each element of `self`.
- `fn lerp(self: Self, rhs: Self, s: f64) -> Self` - Performs a linear interpolation between `self` and `rhs` based on the value `s`, using the
- `fn lerp_monotonic(self: Self, rhs: Self, s: f64) -> Self` - Performs a linear interpolation between `self` and `rhs` based on the value `s`, using the
- `fn move_towards(self: Self, rhs: Self, d: f64) -> Self` - Moves towards `rhs` based on the value `d`.
- `fn midpoint(self: Self, rhs: Self) -> Self` - Calculates the midpoint between `self` and `rhs`.
- `fn abs_diff_eq(self: Self, rhs: Self, max_abs_diff: f64) -> bool` - Returns true if the absolute difference of all elements between `self` and `rhs` is
- `fn clamp_length(self: Self, min: f64, max: f64) -> Self` - Returns a vector with a length no less than `min` and no more than `max`.
- `fn clamp_length_max(self: Self, max: f64) -> Self` - Returns a vector with a length no more than `max`.
- `fn clamp_length_min(self: Self, min: f64) -> Self` - Returns a vector with a length no less than `min`.
- `fn mul_add(self: Self, a: Self, b: Self) -> Self` - Fused multiply-add. Computes `(self * a) + b` element-wise with only one rounding
- `fn reflect(self: Self, normal: Self) -> Self` - Returns the reflection vector for a given incident vector `self` and surface normal
- `fn refract(self: Self, normal: Self, eta: f64) -> Self` - Returns the refraction direction for a given incident vector `self`, surface normal
- `fn angle_between(self: Self, rhs: Self) -> f64` - Returns the angle (in radians) between two vectors in the range `[0, +π]`.
- `fn angle_to(self: Self, rhs: Self, axis: Self) -> f64` - Returns the signed angle (in radians) from `self` to `rhs` around `axis`
- `fn rotate_x(self: Self, angle: f64) -> Self` - Rotates around the x axis by `angle` (in radians).
- `fn rotate_y(self: Self, angle: f64) -> Self` - Rotates around the y axis by `angle` (in radians).
- `fn rotate_z(self: Self, angle: f64) -> Self` - Rotates around the z axis by `angle` (in radians).
- `fn rotate_axis(self: Self, axis: Self, angle: f64) -> Self` - Rotates around `axis` by `angle` (in radians).
- `fn rotate_towards(self: Self, rhs: Self, max_angle: f64) -> Self` - Rotates towards `rhs` up to `max_angle` (in radians).
- `fn any_orthogonal_vector(self: Self) -> Self` - Returns some vector that is orthogonal to the given one.
- `fn any_orthonormal_vector(self: Self) -> Self` - Returns any unit vector that is orthogonal to the given one.
- `fn any_orthonormal_pair(self: Self) -> (Self, Self)` - Given a unit vector return two other vectors that together form a right-handed orthonormal
- `fn slerp(self: Self, rhs: Self, s: f64) -> Self` - Performs a spherical linear interpolation between `self` and `rhs` based on the value `s`.
- `fn as_vec3(self: Self) -> crate::Vec3` - Casts all elements of `self` to `f32`.
- `fn as_vec3a(self: Self) -> crate::Vec3A` - Casts all elements of `self` to `f32`.
- `fn as_i8vec3(self: Self) -> crate::I8Vec3` - Casts all elements of `self` to `i8`.
- `fn as_u8vec3(self: Self) -> crate::U8Vec3` - Casts all elements of `self` to `u8`.
- `fn as_i16vec3(self: Self) -> crate::I16Vec3` - Casts all elements of `self` to `i16`.
- `fn as_u16vec3(self: Self) -> crate::U16Vec3` - Casts all elements of `self` to `u16`.
- `fn as_ivec3(self: Self) -> crate::IVec3` - Casts all elements of `self` to `i32`.
- `fn as_uvec3(self: Self) -> crate::UVec3` - Casts all elements of `self` to `u32`.
- `fn as_i64vec3(self: Self) -> crate::I64Vec3` - Casts all elements of `self` to `i64`.
- `fn as_u64vec3(self: Self) -> crate::U64Vec3` - Casts all elements of `self` to `u64`.

**Traits:** SampleUniform, Zeroable, Pod, Copy

**Trait Implementations:**

- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: f64)`
- **From**
  - `fn from(a: [f64; 3]) -> Self`
- **Rem**
  - `fn rem(self: Self, rhs: &Self) -> Self`
- **From**
  - `fn from(v: UVec3) -> Self`
- **From**
  - `fn from(v: Vec3) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: &Self)`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: f64)`
- **Mul**
  - `fn mul(self: Self, rhs: &f64) -> Self`
- **Sub**
  - `fn sub(self: Self, rhs: f64) -> Self`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut [f64; 3]`
- **Product**
  - `fn product<I>(iter: I) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: Self)`
- **Mul**
  - `fn mul(self: Self, rhs: Self) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: &f64)`
- **Sub**
  - `fn sub(self: Self, rhs: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: &Self)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: f64)`
- **Neg**
  - `fn neg(self: Self) -> Self`
- **Div**
  - `fn div(self: Self, rhs: &f64) -> Self`
- **Index**
  - `fn index(self: &Self, index: usize) -> &<Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut fmt::Formatter) -> fmt::Result`
- **Add**
  - `fn add(self: Self, rhs: f64) -> Self`
- **From**
  - `fn from(t: (f64, f64, f64)) -> Self`
- **From**
  - `fn from(v: IVec3) -> Self`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: &Self)`
- **RelativeEq**
  - `fn default_max_relative() -> <Self as >::Epsilon`
  - `fn relative_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon, max_relative: <Self as >::Epsilon) -> bool`
- **Rem**
  - `fn rem(self: Self, rhs: &f64) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: Self)`
- **Div**
  - `fn div(self: Self, rhs: Self) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: &f64)`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[f64; 3]`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **Add**
  - `fn add(self: Self, rhs: &Self) -> Self`
- **Vec3Swizzles**
  - `fn xx(self: Self) -> DVec2`
  - `fn xy(self: Self) -> DVec2`
  - `fn with_xy(self: Self, rhs: DVec2) -> Self`
  - `fn xz(self: Self) -> DVec2`
  - `fn with_xz(self: Self, rhs: DVec2) -> Self`
  - `fn yx(self: Self) -> DVec2`
  - `fn with_yx(self: Self, rhs: DVec2) -> Self`
  - `fn yy(self: Self) -> DVec2`
  - `fn yz(self: Self) -> DVec2`
  - `fn with_yz(self: Self, rhs: DVec2) -> Self`
  - `fn zx(self: Self) -> DVec2`
  - `fn with_zx(self: Self, rhs: DVec2) -> Self`
  - `fn zy(self: Self) -> DVec2`
  - `fn with_zy(self: Self, rhs: DVec2) -> Self`
  - `fn zz(self: Self) -> DVec2`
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
  - `fn xxxx(self: Self) -> DVec4`
  - `fn xxxy(self: Self) -> DVec4`
  - `fn xxxz(self: Self) -> DVec4`
  - `fn xxyx(self: Self) -> DVec4`
  - `fn xxyy(self: Self) -> DVec4`
  - `fn xxyz(self: Self) -> DVec4`
  - `fn xxzx(self: Self) -> DVec4`
  - `fn xxzy(self: Self) -> DVec4`
  - `fn xxzz(self: Self) -> DVec4`
  - `fn xyxx(self: Self) -> DVec4`
  - `fn xyxy(self: Self) -> DVec4`
  - `fn xyxz(self: Self) -> DVec4`
  - `fn xyyx(self: Self) -> DVec4`
  - `fn xyyy(self: Self) -> DVec4`
  - `fn xyyz(self: Self) -> DVec4`
  - `fn xyzx(self: Self) -> DVec4`
  - `fn xyzy(self: Self) -> DVec4`
  - `fn xyzz(self: Self) -> DVec4`
  - `fn xzxx(self: Self) -> DVec4`
  - `fn xzxy(self: Self) -> DVec4`
  - `fn xzxz(self: Self) -> DVec4`
  - `fn xzyx(self: Self) -> DVec4`
  - `fn xzyy(self: Self) -> DVec4`
  - `fn xzyz(self: Self) -> DVec4`
  - `fn xzzx(self: Self) -> DVec4`
  - `fn xzzy(self: Self) -> DVec4`
  - `fn xzzz(self: Self) -> DVec4`
  - `fn yxxx(self: Self) -> DVec4`
  - `fn yxxy(self: Self) -> DVec4`
  - `fn yxxz(self: Self) -> DVec4`
  - `fn yxyx(self: Self) -> DVec4`
  - `fn yxyy(self: Self) -> DVec4`
  - `fn yxyz(self: Self) -> DVec4`
  - `fn yxzx(self: Self) -> DVec4`
  - `fn yxzy(self: Self) -> DVec4`
  - `fn yxzz(self: Self) -> DVec4`
  - `fn yyxx(self: Self) -> DVec4`
  - `fn yyxy(self: Self) -> DVec4`
  - `fn yyxz(self: Self) -> DVec4`
  - `fn yyyx(self: Self) -> DVec4`
  - `fn yyyy(self: Self) -> DVec4`
  - `fn yyyz(self: Self) -> DVec4`
  - `fn yyzx(self: Self) -> DVec4`
  - `fn yyzy(self: Self) -> DVec4`
  - `fn yyzz(self: Self) -> DVec4`
  - `fn yzxx(self: Self) -> DVec4`
  - `fn yzxy(self: Self) -> DVec4`
  - `fn yzxz(self: Self) -> DVec4`
  - `fn yzyx(self: Self) -> DVec4`
  - `fn yzyy(self: Self) -> DVec4`
  - `fn yzyz(self: Self) -> DVec4`
  - `fn yzzx(self: Self) -> DVec4`
  - `fn yzzy(self: Self) -> DVec4`
  - `fn yzzz(self: Self) -> DVec4`
  - `fn zxxx(self: Self) -> DVec4`
  - `fn zxxy(self: Self) -> DVec4`
  - `fn zxxz(self: Self) -> DVec4`
  - `fn zxyx(self: Self) -> DVec4`
  - `fn zxyy(self: Self) -> DVec4`
  - `fn zxyz(self: Self) -> DVec4`
  - `fn zxzx(self: Self) -> DVec4`
  - `fn zxzy(self: Self) -> DVec4`
  - `fn zxzz(self: Self) -> DVec4`
  - `fn zyxx(self: Self) -> DVec4`
  - `fn zyxy(self: Self) -> DVec4`
  - `fn zyxz(self: Self) -> DVec4`
  - `fn zyyx(self: Self) -> DVec4`
  - `fn zyyy(self: Self) -> DVec4`
  - `fn zyyz(self: Self) -> DVec4`
  - `fn zyzx(self: Self) -> DVec4`
  - `fn zyzy(self: Self) -> DVec4`
  - `fn zyzz(self: Self) -> DVec4`
  - `fn zzxx(self: Self) -> DVec4`
  - `fn zzxy(self: Self) -> DVec4`
  - `fn zzxz(self: Self) -> DVec4`
  - `fn zzyx(self: Self) -> DVec4`
  - `fn zzyy(self: Self) -> DVec4`
  - `fn zzyz(self: Self) -> DVec4`
  - `fn zzzx(self: Self) -> DVec4`
  - `fn zzzy(self: Self) -> DVec4`
  - `fn zzzz(self: Self) -> DVec4`
- **Rem**
  - `fn rem(self: Self, rhs: Self) -> Self`
- **From**
  - `fn from(v: BVec3) -> Self`
- **From**
  - `fn from(v: BVec3A) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: f64)`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Mul**
  - `fn mul(self: Self, rhs: f64) -> Self`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: &Self)`
- **Sub**
  - `fn sub(self: Self, rhs: &f64) -> Self`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: Self)`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: &f64)`
- **From**
  - `fn from((v, z): (DVec2, f64)) -> Self`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: Self)`
- **Mul**
  - `fn mul(self: Self, rhs: &Self) -> Self`
- **Sub**
  - `fn sub(self: Self, rhs: Self) -> Self`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: &f64)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: f64)`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **Product**
  - `fn product<I>(iter: I) -> Self`
- **Div**
  - `fn div(self: Self, rhs: f64) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: &Self)`
- **Add**
  - `fn add(self: Self, rhs: &f64) -> Self`
- **AbsDiffEq**
  - `fn default_epsilon() -> <Self as >::Epsilon`
  - `fn abs_diff_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon) -> bool`
- **Rem**
  - `fn rem(self: Self, rhs: f64) -> Self`
- **UlpsEq**
  - `fn default_max_ulps() -> u32`
  - `fn ulps_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon, max_ulps: u32) -> bool`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: Self)`
- **Div**
  - `fn div(self: Self, rhs: &Self) -> Self`
- **Add**
  - `fn add(self: Self, rhs: Self) -> Self`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: &f64)`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: usize) -> & mut <Self as >::Output`



## glam::f64::dvec3::dvec3

*Function*

Creates a 3-dimensional vector.

```rust
fn dvec3(x: f64, y: f64, z: f64) -> DVec3
```



