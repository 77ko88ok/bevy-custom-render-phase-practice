**glam > f64 > dvec2**

# Module: f64::dvec2

## Contents

**Structs**

- [`DVec2`](#dvec2) - A 2-dimensional vector.

**Functions**

- [`dvec2`](#dvec2) - Creates a 2-dimensional vector.

---

## glam::f64::dvec2::DVec2

*Struct*

A 2-dimensional vector.

**Fields:**
- `x: f64`
- `y: f64`

**Methods:**

- `fn new(x: f64, y: f64) -> Self` - Creates a new vector.
- `fn splat(v: f64) -> Self` - Creates a vector with all elements set to `v`.
- `fn map<F>(self: Self, f: F) -> Self` - Returns a vector containing each element of `self` modified by a mapping function `f`.
- `fn select(mask: BVec2, if_true: Self, if_false: Self) -> Self` - Creates a vector from the elements in `if_true` and `if_false`, selecting which to use
- `fn from_array(a: [f64; 2]) -> Self` - Creates a new vector from an array.
- `fn to_array(self: &Self) -> [f64; 2]` - Converts `self` to `[x, y]`
- `fn from_slice(slice: &[f64]) -> Self` - Creates a vector from the first 2 values in `slice`.
- `fn write_to_slice(self: Self, slice: & mut [f64])` - Writes the elements of `self` to the first 2 elements in `slice`.
- `fn extend(self: Self, z: f64) -> DVec3` - Creates a 3D vector from `self` and the given `z` value.
- `fn with_x(self: Self, x: f64) -> Self` - Creates a 2D vector from `self` with the given value of `x`.
- `fn with_y(self: Self, y: f64) -> Self` - Creates a 2D vector from `self` with the given value of `y`.
- `fn dot(self: Self, rhs: Self) -> f64` - Computes the dot product of `self` and `rhs`.
- `fn dot_into_vec(self: Self, rhs: Self) -> Self` - Returns a vector where every component is the dot product of `self` and `rhs`.
- `fn min(self: Self, rhs: Self) -> Self` - Returns a vector containing the minimum values for each element of `self` and `rhs`.
- `fn max(self: Self, rhs: Self) -> Self` - Returns a vector containing the maximum values for each element of `self` and `rhs`.
- `fn clamp(self: Self, min: Self, max: Self) -> Self` - Component-wise clamping of values, similar to [`f64::clamp`].
- `fn min_element(self: Self) -> f64` - Returns the horizontal minimum of `self`.
- `fn max_element(self: Self) -> f64` - Returns the horizontal maximum of `self`.
- `fn min_position(self: Self) -> usize` - Returns the index of the first minimum element of `self`.
- `fn max_position(self: Self) -> usize` - Returns the index of the first maximum element of `self`.
- `fn element_sum(self: Self) -> f64` - Returns the sum of all elements of `self`.
- `fn element_product(self: Self) -> f64` - Returns the product of all elements of `self`.
- `fn cmpeq(self: Self, rhs: Self) -> BVec2` - Returns a vector mask containing the result of a `==` comparison for each element of
- `fn cmpne(self: Self, rhs: Self) -> BVec2` - Returns a vector mask containing the result of a `!=` comparison for each element of
- `fn cmpge(self: Self, rhs: Self) -> BVec2` - Returns a vector mask containing the result of a `>=` comparison for each element of
- `fn cmpgt(self: Self, rhs: Self) -> BVec2` - Returns a vector mask containing the result of a `>` comparison for each element of
- `fn cmple(self: Self, rhs: Self) -> BVec2` - Returns a vector mask containing the result of a `<=` comparison for each element of
- `fn cmplt(self: Self, rhs: Self) -> BVec2` - Returns a vector mask containing the result of a `<` comparison for each element of
- `fn abs(self: Self) -> Self` - Returns a vector containing the absolute value of each element of `self`.
- `fn signum(self: Self) -> Self` - Returns a vector with elements representing the sign of `self`.
- `fn copysign(self: Self, rhs: Self) -> Self` - Returns a vector with signs of `rhs` and the magnitudes of `self`.
- `fn is_negative_bitmask(self: Self) -> u32` - Returns a bitmask with the lowest 2 bits set to the sign bits from the elements of `self`.
- `fn is_negative_mask(self: Self) -> BVec2` - Returns a mask indicating which components are negative.
- `fn is_finite(self: Self) -> bool` - Returns `true` if, and only if, all elements are finite.  If any element is either
- `fn is_finite_mask(self: Self) -> BVec2` - Performs `is_finite` on each element of self, returning a vector mask of the results.
- `fn is_nan(self: Self) -> bool` - Returns `true` if any elements are `NaN`.
- `fn is_nan_mask(self: Self) -> BVec2` - Performs `is_nan` on each element of self, returning a vector mask of the results.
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
- `fn from_angle(angle: f64) -> Self` - Creates a 2D vector containing `[angle.cos(), angle.sin()]`. This can be used in
- `fn to_angle(self: Self) -> f64` - Returns the angle (in radians) of this vector in the range `[-π, +π]`.
- `fn angle_to(self: Self, rhs: Self) -> f64` - Returns the angle of rotation (in radians) from `self` to `rhs` in the range `[-π, +π]`.
- `fn perp(self: Self) -> Self` - Returns a vector that is equal to `self` rotated by 90 degrees.
- `fn perp_dot(self: Self, rhs: Self) -> f64` - The perpendicular dot product of `self` and `rhs`.
- `fn rotate(self: Self, rhs: Self) -> Self` - Returns `rhs` rotated by the angle of `self`. If `self` is normalized,
- `fn rotate_angle(self: Self, angle: f64) -> Self` - Rotates `self` by `angle` (in radians), equivalent to
- `fn rotate_towards(self: Self, rhs: Self, max_angle: f64) -> Self` - Rotates towards `rhs` up to `max_angle` (in radians).
- `fn as_vec2(self: Self) -> crate::Vec2` - Casts all elements of `self` to `f32`.
- `fn as_i8vec2(self: Self) -> crate::I8Vec2` - Casts all elements of `self` to `i8`.
- `fn as_u8vec2(self: Self) -> crate::U8Vec2` - Casts all elements of `self` to `u8`.
- `fn as_i16vec2(self: Self) -> crate::I16Vec2` - Casts all elements of `self` to `i16`.
- `fn as_u16vec2(self: Self) -> crate::U16Vec2` - Casts all elements of `self` to `u16`.
- `fn as_ivec2(self: Self) -> crate::IVec2` - Casts all elements of `self` to `i32`.
- `fn as_uvec2(self: Self) -> crate::UVec2` - Casts all elements of `self` to `u32`.
- `fn as_i64vec2(self: Self) -> crate::I64Vec2` - Casts all elements of `self` to `i64`.
- `fn as_u64vec2(self: Self) -> crate::U64Vec2` - Casts all elements of `self` to `u64`.

**Traits:** Copy, SampleUniform, Zeroable, Pod

**Trait Implementations:**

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
  - `fn from(v: IVec2) -> Self`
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
- **From**
  - `fn from(v: BVec2) -> Self`
- **Div**
  - `fn div(self: Self, rhs: &Self) -> Self`
- **Add**
  - `fn add(self: Self, rhs: Self) -> Self`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: &f64)`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: usize) -> & mut <Self as >::Output`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: f64)`
- **From**
  - `fn from(a: [f64; 2]) -> Self`
- **Rem**
  - `fn rem(self: Self, rhs: &Self) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: &Self)`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: f64)`
- **Mul**
  - `fn mul(self: Self, rhs: &f64) -> Self`
- **Sub**
  - `fn sub(self: Self, rhs: f64) -> Self`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut [f64; 2]`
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
  - `fn from(t: (f64, f64)) -> Self`
- **From**
  - `fn from(v: UVec2) -> Self`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: &Self)`
- **RelativeEq**
  - `fn default_max_relative() -> <Self as >::Epsilon`
  - `fn relative_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon, max_relative: <Self as >::Epsilon) -> bool`
- **Rem**
  - `fn rem(self: Self, rhs: &f64) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: Self)`
- **Vec2Swizzles**
  - `fn xx(self: Self) -> Self`
  - `fn yx(self: Self) -> Self`
  - `fn yy(self: Self) -> Self`
  - `fn xxx(self: Self) -> DVec3`
  - `fn xxy(self: Self) -> DVec3`
  - `fn xyx(self: Self) -> DVec3`
  - `fn xyy(self: Self) -> DVec3`
  - `fn yxx(self: Self) -> DVec3`
  - `fn yxy(self: Self) -> DVec3`
  - `fn yyx(self: Self) -> DVec3`
  - `fn yyy(self: Self) -> DVec3`
  - `fn xxxx(self: Self) -> DVec4`
  - `fn xxxy(self: Self) -> DVec4`
  - `fn xxyx(self: Self) -> DVec4`
  - `fn xxyy(self: Self) -> DVec4`
  - `fn xyxx(self: Self) -> DVec4`
  - `fn xyxy(self: Self) -> DVec4`
  - `fn xyyx(self: Self) -> DVec4`
  - `fn xyyy(self: Self) -> DVec4`
  - `fn yxxx(self: Self) -> DVec4`
  - `fn yxxy(self: Self) -> DVec4`
  - `fn yxyx(self: Self) -> DVec4`
  - `fn yxyy(self: Self) -> DVec4`
  - `fn yyxx(self: Self) -> DVec4`
  - `fn yyxy(self: Self) -> DVec4`
  - `fn yyyx(self: Self) -> DVec4`
  - `fn yyyy(self: Self) -> DVec4`
- **From**
  - `fn from(v: Vec2) -> Self`
- **Div**
  - `fn div(self: Self, rhs: Self) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: &f64)`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[f64; 2]`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **Add**
  - `fn add(self: Self, rhs: &Self) -> Self`
- **Rem**
  - `fn rem(self: Self, rhs: Self) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: f64)`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Mul**
  - `fn mul(self: Self, rhs: f64) -> Self`



## glam::f64::dvec2::dvec2

*Function*

Creates a 2-dimensional vector.

```rust
fn dvec2(x: f64, y: f64) -> DVec2
```



