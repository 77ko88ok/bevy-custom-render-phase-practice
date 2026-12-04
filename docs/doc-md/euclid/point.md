**euclid > point**

# Module: point

## Contents

**Structs**

- [`Point2D`](#point2d) - A 2d Point tagged with a unit.
- [`Point3D`](#point3d) - A 3d Point tagged with a unit.

**Functions**

- [`point2`](#point2) - Shorthand for `Point2D::new(x, y)`.
- [`point3`](#point3) - Shorthand for `Point3D::new(x, y)`.

---

## euclid::point::Point2D

*Struct*

A 2d Point tagged with a unit.

**Generic Parameters:**
- T
- U

**Fields:**
- `x: T`
- `y: T`

**Methods:**

- `fn origin() -> Self` - Constructor, setting all components to zero.
- `fn zero() -> Self` - The same as [`Point2D::origin`].
- `fn new(x: T, y: T) -> Self` - Constructor taking scalar values directly.
- `fn from_lengths(x: Length<T, U>, y: Length<T, U>) -> Self` - Constructor taking properly Lengths instead of scalar values.
- `fn splat(v: T) -> Self` - Constructor setting all components to the same value.
- `fn from_untyped(p: Point2D<T, UnknownUnit>) -> Self` - Tag a unitless value with units.
- `fn map<V, F>(self: Self, f: F) -> Point2D<V, U>` - Apply the function `f` to each component of this point.
- `fn zip<V, F>(self: Self, rhs: Self, f: F) -> Vector2D<V, U>` - Apply the function `f` to each pair of components of this point and `rhs`.
- `fn min(self: Self, other: Self) -> Self`
- `fn max(self: Self, other: Self) -> Self`
- `fn clamp(self: Self, start: Self, end: Self) -> Self` - Returns the point each component of which clamped by corresponding
- `fn add_size(self: Self, other: &Size2D<T, U>) -> Self`
- `fn rem_euclid(self: &Self, other: &Size2D<T, U>) -> Self` - Calculates the least nonnegative remainder of `self (mod other)`.
- `fn div_euclid(self: &Self, other: &Size2D<T, U>) -> Self` - Calculates Euclidean division, the matching method for `rem_euclid`.
- `fn cast<NewT>(self: Self) -> Point2D<NewT, U>` - Cast from one numeric representation to another, preserving the units.
- `fn try_cast<NewT>(self: Self) -> Option<Point2D<NewT, U>>` - Fallible cast from one numeric representation to another, preserving the units.
- `fn to_f32(self: Self) -> Point2D<f32, U>` - Cast into an `f32` point.
- `fn to_f64(self: Self) -> Point2D<f64, U>` - Cast into an `f64` point.
- `fn to_usize(self: Self) -> Point2D<usize, U>` - Cast into an `usize` point, truncating decimals if any.
- `fn to_u32(self: Self) -> Point2D<u32, U>` - Cast into an `u32` point, truncating decimals if any.
- `fn to_i32(self: Self) -> Point2D<i32, U>` - Cast into an `i32` point, truncating decimals if any.
- `fn to_i64(self: Self) -> Point2D<i64, U>` - Cast into an `i64` point, truncating decimals if any.
- `fn extend(self: Self, z: T) -> Point3D<T, U>` - Create a 3d point from this one, using the specified z value.
- `fn to_vector(self: Self) -> Vector2D<T, U>` - Cast this point into a vector.
- `fn yx(self: Self) -> Self` - Swap x and y.
- `fn to_untyped(self: Self) -> Point2D<T, UnknownUnit>` - Drop the units, preserving only the numeric value.
- `fn cast_unit<V>(self: Self) -> Point2D<T, V>` - Cast the unit, preserving the numeric value.
- `fn to_array(self: Self) -> [T; 2]` - Cast into an array with x and y.
- `fn to_tuple(self: Self) -> (T, T)` - Cast into a tuple with x and y.
- `fn to_3d(self: Self) -> Point3D<T, U>` - Convert into a 3d point with z-coordinate equals to zero.
- `fn round(self: Self) -> Self` - Rounds each component to the nearest integer value.
- `fn ceil(self: Self) -> Self` - Rounds each component to the smallest integer equal or greater than the original value.
- `fn floor(self: Self) -> Self` - Rounds each component to the biggest integer equal or lower than the original value.
- `fn lerp(self: Self, other: Self, t: T) -> Self` - Linearly interpolate between this point and another point.

**Traits:** Eq, Copy

**Trait Implementations:**

- **From**
  - `fn from(tuple: (T, T)) -> Self`
- **Default**
  - `fn default() -> Self`
- **DivAssign**
  - `fn div_assign(self: & mut Self, scale: Scale<T, U, U>)`
- **Sub**
  - `fn sub(self: Self, other: Size2D<T, U>) -> <Self as >::Output`
- **Add**
  - `fn add(self: Self, other: Vector2D<T, U>) -> <Self as >::Output`
- **Neg**
  - `fn neg(self: Self) -> <Self as >::Output`
- **DivAssign**
  - `fn div_assign(self: & mut Self, scale: T)`
- **Zero**
  - `fn zero() -> Self`
- **Add**
  - `fn add(self: Self, other: Size2D<T, U>) -> <Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Div**
  - `fn div(self: Self, scale: Scale<T, U1, U2>) -> <Self as >::Output`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, scale: Scale<T, U, U>)`
- **Div**
  - `fn div(self: Self, scale: T) -> <Self as >::Output`
- **Ceil**
  - `fn ceil(self: Self) -> Self` - See [`Point2D::ceil`].
- **MulAssign**
  - `fn mul_assign(self: & mut Self, scale: T)`
- **Floor**
  - `fn floor(self: Self) -> Self` - See [`Point2D::floor`].
- **From**
  - `fn from([x, y]: [T; 2]) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, h: & mut H)`
- **Round**
  - `fn round(self: Self) -> Self` - See [`Point2D::round`].
- **Mul**
  - `fn mul(self: Self, scale: Scale<T, U1, U2>) -> <Self as >::Output`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Vector2D<T, U>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Mul**
  - `fn mul(self: Self, scale: T) -> <Self as >::Output`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Size2D<T, U>)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: Vector2D<T, U>)`
- **Sub**
  - `fn sub(self: Self, other: Vector2D<T, U>) -> <Self as >::Output`
- **Sub**
  - `fn sub(self: Self, other: Self) -> <Self as >::Output`
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: Size2D<T, U>)`



## euclid::point::Point3D

*Struct*

A 3d Point tagged with a unit.

**Generic Parameters:**
- T
- U

**Fields:**
- `x: T`
- `y: T`
- `z: T`

**Methods:**

- `fn min(self: Self, other: Self) -> Self`
- `fn max(self: Self, other: Self) -> Self`
- `fn clamp(self: Self, start: Self, end: Self) -> Self` - Returns the point each component of which clamped by corresponding
- `fn add_size(self: Self, other: Size3D<T, U>) -> Self`
- `fn rem_euclid(self: &Self, other: &Size3D<T, U>) -> Self` - Calculates the least nonnegative remainder of `self (mod other)`.
- `fn div_euclid(self: &Self, other: &Size3D<T, U>) -> Self` - Calculates Euclidean division, the matching method for `rem_euclid`.
- `fn cast<NewT>(self: Self) -> Point3D<NewT, U>` - Cast from one numeric representation to another, preserving the units.
- `fn try_cast<NewT>(self: Self) -> Option<Point3D<NewT, U>>` - Fallible cast from one numeric representation to another, preserving the units.
- `fn to_f32(self: Self) -> Point3D<f32, U>` - Cast into an `f32` point.
- `fn to_f64(self: Self) -> Point3D<f64, U>` - Cast into an `f64` point.
- `fn to_usize(self: Self) -> Point3D<usize, U>` - Cast into an `usize` point, truncating decimals if any.
- `fn to_u32(self: Self) -> Point3D<u32, U>` - Cast into an `u32` point, truncating decimals if any.
- `fn to_i32(self: Self) -> Point3D<i32, U>` - Cast into an `i32` point, truncating decimals if any.
- `fn to_i64(self: Self) -> Point3D<i64, U>` - Cast into an `i64` point, truncating decimals if any.
- `fn to_vector(self: Self) -> Vector3D<T, U>` - Cast this point into a vector.
- `fn xy(self: Self) -> Point2D<T, U>` - Returns a 2d point using this point's x and y coordinates
- `fn xz(self: Self) -> Point2D<T, U>` - Returns a 2d point using this point's x and z coordinates
- `fn yz(self: Self) -> Point2D<T, U>` - Returns a 2d point using this point's x and z coordinates
- `fn to_array(self: Self) -> [T; 3]` - Cast into an array with x, y and z.
- `fn to_array_4d(self: Self) -> [T; 4]`
- `fn to_tuple(self: Self) -> (T, T, T)` - Cast into a tuple with x, y and z.
- `fn to_tuple_4d(self: Self) -> (T, T, T, T)`
- `fn to_untyped(self: Self) -> Point3D<T, UnknownUnit>` - Drop the units, preserving only the numeric value.
- `fn cast_unit<V>(self: Self) -> Point3D<T, V>` - Cast the unit, preserving the numeric value.
- `fn to_2d(self: Self) -> Point2D<T, U>` - Convert into a 2d point.
- `fn round(self: Self) -> Self` - Rounds each component to the nearest integer value.
- `fn ceil(self: Self) -> Self` - Rounds each component to the smallest integer equal or greater than the original value.
- `fn floor(self: Self) -> Self` - Rounds each component to the biggest integer equal or lower than the original value.
- `fn lerp(self: Self, other: Self, t: T) -> Self` - Linearly interpolate between this point and another point.
- `fn origin() -> Self` - Constructor, setting all components to zero.
- `fn zero() -> Self` - The same as [`Point3D::origin`].
- `fn new(x: T, y: T, z: T) -> Self` - Constructor taking scalar values directly.
- `fn from_lengths(x: Length<T, U>, y: Length<T, U>, z: Length<T, U>) -> Self` - Constructor taking properly Lengths instead of scalar values.
- `fn splat(v: T) -> Self` - Constructor setting all components to the same value.
- `fn from_untyped(p: Point3D<T, UnknownUnit>) -> Self` - Tag a unitless value with units.
- `fn map<V, F>(self: Self, f: F) -> Point3D<V, U>` - Apply the function `f` to each component of this point.
- `fn zip<V, F>(self: Self, rhs: Self, f: F) -> Vector3D<V, U>` - Apply the function `f` to each pair of components of this point and `rhs`.

**Traits:** Copy, Eq

**Trait Implementations:**

- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Vector3D<T, U>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Mul**
  - `fn mul(self: Self, scale: T) -> <Self as >::Output`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Size3D<T, U>)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: Vector3D<T, U>)`
- **Sub**
  - `fn sub(self: Self, other: Vector3D<T, U>) -> <Self as >::Output`
- **Sub**
  - `fn sub(self: Self, other: Self) -> <Self as >::Output`
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: Size3D<T, U>)`
- **From**
  - `fn from(tuple: (T, T, T)) -> Self`
- **Default**
  - `fn default() -> Self`
- **DivAssign**
  - `fn div_assign(self: & mut Self, scale: Scale<T, U, U>)`
- **Sub**
  - `fn sub(self: Self, other: Size3D<T, U>) -> <Self as >::Output`
- **Add**
  - `fn add(self: Self, other: Vector3D<T, U>) -> <Self as >::Output`
- **Neg**
  - `fn neg(self: Self) -> <Self as >::Output`
- **DivAssign**
  - `fn div_assign(self: & mut Self, scale: T)`
- **Ceil**
  - `fn ceil(self: Self) -> Self` - See [`Point3D::ceil`].
- **Add**
  - `fn add(self: Self, other: Size3D<T, U>) -> <Self as >::Output`
- **Floor**
  - `fn floor(self: Self) -> Self` - See [`Point3D::floor`].
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Round**
  - `fn round(self: Self) -> Self` - See [`Point3D::round`].
- **Div**
  - `fn div(self: Self, scale: Scale<T, U1, U2>) -> <Self as >::Output`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, scale: Scale<T, U, U>)`
- **Div**
  - `fn div(self: Self, scale: T) -> <Self as >::Output`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, scale: T)`
- **From**
  - `fn from([x, y, z]: [T; 3]) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, h: & mut H)`
- **Mul**
  - `fn mul(self: Self, scale: Scale<T, U1, U2>) -> <Self as >::Output`
- **Zero**
  - `fn zero() -> Self`



## euclid::point::point2

*Function*

Shorthand for `Point2D::new(x, y)`.

```rust
fn point2<T, U>(x: T, y: T) -> Point2D<T, U>
```



## euclid::point::point3

*Function*

Shorthand for `Point3D::new(x, y)`.

```rust
fn point3<T, U>(x: T, y: T, z: T) -> Point3D<T, U>
```



