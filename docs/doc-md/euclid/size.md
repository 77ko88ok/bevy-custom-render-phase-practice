**euclid > size**

# Module: size

## Contents

**Structs**

- [`Size2D`](#size2d) - A 2d size tagged with a unit.
- [`Size3D`](#size3d) - A 3d size tagged with a unit.

**Functions**

- [`size2`](#size2) - Shorthand for `Size2D::new(w, h)`.
- [`size3`](#size3) - Shorthand for `Size3D::new(w, h, d)`.

---

## euclid::size::Size2D

*Struct*

A 2d size tagged with a unit.

**Generic Parameters:**
- T
- U

**Fields:**
- `width: T` - The extent of the element in the `U` units along the `x` axis (usually horizontal).
- `height: T` - The extent of the element in the `U` units along the `y` axis (usually vertical).

**Methods:**

- `fn min(self: Self, other: Self) -> Self` - Returns the size each component of which are minimum of this size and another.
- `fn max(self: Self, other: Self) -> Self` - Returns the size each component of which are maximum of this size and another.
- `fn clamp(self: Self, start: Self, end: Self) -> Self` - Returns the size each component of which clamped by corresponding
- `fn contains(self: Self, other: Self) -> bool`
- `fn greater_than(self: Self, other: Self) -> BoolVector2D` - Returns vector with results of "greater then" operation on each component.
- `fn lower_than(self: Self, other: Self) -> BoolVector2D` - Returns vector with results of "lower then" operation on each component.
- `fn is_empty(self: Self) -> bool` - Returns `true` if any component of size is zero, negative, or NaN.
- `fn equal(self: Self, other: Self) -> BoolVector2D` - Returns vector with results of "equal" operation on each component.
- `fn not_equal(self: Self, other: Self) -> BoolVector2D` - Returns vector with results of "not equal" operation on each component.
- `fn cast<NewT>(self: Self) -> Size2D<NewT, U>` - Cast from one numeric representation to another, preserving the units.
- `fn try_cast<NewT>(self: Self) -> Option<Size2D<NewT, U>>` - Fallible cast from one numeric representation to another, preserving the units.
- `fn to_f32(self: Self) -> Size2D<f32, U>` - Cast into an `f32` size.
- `fn to_f64(self: Self) -> Size2D<f64, U>` - Cast into an `f64` size.
- `fn to_usize(self: Self) -> Size2D<usize, U>` - Cast into an `uint` size, truncating decimals if any.
- `fn to_u32(self: Self) -> Size2D<u32, U>` - Cast into an `u32` size, truncating decimals if any.
- `fn to_u64(self: Self) -> Size2D<u64, U>` - Cast into an `u64` size, truncating decimals if any.
- `fn to_i32(self: Self) -> Size2D<i32, U>` - Cast into an `i32` size, truncating decimals if any.
- `fn to_i64(self: Self) -> Size2D<i64, U>` - Cast into an `i64` size, truncating decimals if any.
- `fn abs(self: Self) -> Self` - Computes the absolute value of each component.
- `fn is_positive(self: Self) -> bool` - Returns `true` if both components is positive and `false` any component is zero or negative.
- `fn to_array(self: Self) -> [T; 2]` - Return this size as an array of two elements (width, then height).
- `fn to_tuple(self: Self) -> (T, T)` - Return this size as a tuple of two elements (width, then height).
- `fn to_vector(self: Self) -> Vector2D<T, U>` - Return this size as a vector with width and height.
- `fn to_untyped(self: Self) -> Size2D<T, UnknownUnit>` - Drop the units, preserving only the numeric value.
- `fn cast_unit<V>(self: Self) -> Size2D<T, V>` - Cast the unit
- `fn round(self: Self) -> Self` - Rounds each component to the nearest integer value.
- `fn ceil(self: Self) -> Self` - Rounds each component to the smallest integer equal or greater than the original value.
- `fn floor(self: Self) -> Self` - Rounds each component to the biggest integer equal or lower than the original value.
- `fn area(self: Self) -> <T as >::Output` - Returns result of multiplication of both components
- `fn lerp(self: Self, other: Self, t: T) -> Self` - Linearly interpolate each component between this size and another size.
- `fn zero() -> Self` - The same as [`Zero::zero`] but available without importing trait.
- `fn new(width: T, height: T) -> Self` - Constructor taking scalar values.
- `fn from_lengths(width: Length<T, U>, height: Length<T, U>) -> Self` - Constructor taking scalar strongly typed lengths.
- `fn splat(v: T) -> Self` - Constructor setting all components to the same value.
- `fn from_untyped(p: Size2D<T, UnknownUnit>) -> Self` - Tag a unitless value with units.

**Traits:** Copy, Eq

**Trait Implementations:**

- **MulAssign**
  - `fn mul_assign(self: & mut Self, other: Scale<T, U, U>)`
- **Mul**
  - `fn mul(self: Self, scale: T) -> <Self as >::Output`
- **Hash**
  - `fn hash<H>(self: &Self, h: & mut H)`
- **Div**
  - `fn div(self: Self, scale: Scale<T, U1, U2>) -> <Self as >::Output`
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: Self)`
- **Sub**
  - `fn sub(self: Self, other: Self) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Mul**
  - `fn mul(self: Self, scale: Scale<T, U1, U2>) -> <Self as >::Output`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(tuple: (T, T)) -> Self`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **From**
  - `fn from(v: Vector2D<T, U>) -> Self`
- **Default**
  - `fn default() -> Self`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **DivAssign**
  - `fn div_assign(self: & mut Self, other: T)`
- **Neg**
  - `fn neg(self: Self) -> <Self as >::Output`
- **Ceil**
  - `fn ceil(self: Self) -> Self` - See [`Size2D::ceil`].
- **Zero**
  - `fn zero() -> Self`
- **Floor**
  - `fn floor(self: Self) -> Self` - See [`Size2D::floor`].
- **Round**
  - `fn round(self: Self) -> Self` - See [`Size2D::round`].
- **Add**
  - `fn add(self: Self, other: Self) -> <Self as >::Output`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, other: T)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **DivAssign**
  - `fn div_assign(self: & mut Self, other: Scale<T, U, U>)`
- **From**
  - `fn from([w, h]: [T; 2]) -> Self`
- **Add**
  - `fn add(self: Self, other: &Self) -> Self`
- **Div**
  - `fn div(self: Self, scale: T) -> <Self as >::Output`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)`



## euclid::size::Size3D

*Struct*

A 3d size tagged with a unit.

**Generic Parameters:**
- T
- U

**Fields:**
- `width: T` - The extent of the element in the `U` units along the `x` axis.
- `height: T` - The extent of the element in the `U` units along the `y` axis.
- `depth: T` - The extent of the element in the `U` units along the `z` axis.

**Methods:**

- `fn equal(self: Self, other: Self) -> BoolVector3D` - Returns vector with results of "equal" operation on each component.
- `fn not_equal(self: Self, other: Self) -> BoolVector3D` - Returns vector with results of "not equal" operation on each component.
- `fn to_array(self: Self) -> [T; 3]` - Return this size as an array of three elements (width, then height, then depth).
- `fn to_tuple(self: Self) -> (T, T, T)` - Return this size as an array of three elements (width, then height, then depth).
- `fn to_vector(self: Self) -> Vector3D<T, U>` - Return this size as a vector with width, height and depth.
- `fn to_untyped(self: Self) -> Size3D<T, UnknownUnit>` - Drop the units, preserving only the numeric value.
- `fn cast_unit<V>(self: Self) -> Size3D<T, V>` - Cast the unit
- `fn round(self: Self) -> Self` - Rounds each component to the nearest integer value.
- `fn ceil(self: Self) -> Self` - Rounds each component to the smallest integer equal or greater than the original value.
- `fn floor(self: Self) -> Self` - Rounds each component to the biggest integer equal or lower than the original value.
- `fn volume(self: Self) -> T` - Returns result of multiplication of all components
- `fn lerp(self: Self, other: Self, t: T) -> Self` - Linearly interpolate between this size and another size.
- `fn zero() -> Self` - The same as [`Zero::zero`] but available without importing trait.
- `fn new(width: T, height: T, depth: T) -> Self` - Constructor taking scalar values.
- `fn from_lengths(width: Length<T, U>, height: Length<T, U>, depth: Length<T, U>) -> Self` - Constructor taking scalar strongly typed lengths.
- `fn splat(v: T) -> Self` - Constructor setting all components to the same value.
- `fn from_untyped(p: Size3D<T, UnknownUnit>) -> Self` - Tag a unitless value with units.
- `fn cast<NewT>(self: Self) -> Size3D<NewT, U>` - Cast from one numeric representation to another, preserving the units.
- `fn try_cast<NewT>(self: Self) -> Option<Size3D<NewT, U>>` - Fallible cast from one numeric representation to another, preserving the units.
- `fn to_f32(self: Self) -> Size3D<f32, U>` - Cast into an `f32` size.
- `fn to_f64(self: Self) -> Size3D<f64, U>` - Cast into an `f64` size.
- `fn to_usize(self: Self) -> Size3D<usize, U>` - Cast into an `uint` size, truncating decimals if any.
- `fn to_u32(self: Self) -> Size3D<u32, U>` - Cast into an `u32` size, truncating decimals if any.
- `fn to_i32(self: Self) -> Size3D<i32, U>` - Cast into an `i32` size, truncating decimals if any.
- `fn to_i64(self: Self) -> Size3D<i64, U>` - Cast into an `i64` size, truncating decimals if any.
- `fn abs(self: Self) -> Self` - Computes the absolute value of each component.
- `fn is_positive(self: Self) -> bool` - Returns `true` if all components is positive and `false` any component is zero or negative.
- `fn min(self: Self, other: Self) -> Self` - Returns the size each component of which are minimum of this size and another.
- `fn max(self: Self, other: Self) -> Self` - Returns the size each component of which are maximum of this size and another.
- `fn clamp(self: Self, start: Self, end: Self) -> Self` - Returns the size each component of which clamped by corresponding
- `fn contains(self: Self, other: Self) -> bool`
- `fn greater_than(self: Self, other: Self) -> BoolVector3D` - Returns vector with results of "greater than" operation on each component.
- `fn lower_than(self: Self, other: Self) -> BoolVector3D` - Returns vector with results of "lower than" operation on each component.
- `fn is_empty(self: Self) -> bool` - Returns `true` if any component of size is zero, negative or NaN.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **DivAssign**
  - `fn div_assign(self: & mut Self, other: T)`
- **Neg**
  - `fn neg(self: Self) -> <Self as >::Output`
- **Add**
  - `fn add(self: Self, other: Self) -> <Self as >::Output`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, other: T)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **From**
  - `fn from([w, h, d]: [T; 3]) -> Self`
- **Add**
  - `fn add(self: Self, other: &Self) -> Self`
- **Zero**
  - `fn zero() -> Self`
- **Div**
  - `fn div(self: Self, scale: T) -> <Self as >::Output`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, other: Scale<T, U, U>)`
- **Mul**
  - `fn mul(self: Self, scale: T) -> <Self as >::Output`
- **Hash**
  - `fn hash<H>(self: &Self, h: & mut H)`
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: Self)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, other: Scale<T, U, U>)`
- **Sub**
  - `fn sub(self: Self, other: Self) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ceil**
  - `fn ceil(self: Self) -> Self` - See [`Size3D::ceil`].
- **Div**
  - `fn div(self: Self, scale: Scale<T, U1, U2>) -> <Self as >::Output`
- **Floor**
  - `fn floor(self: Self) -> Self` - See [`Size3D::floor`].
- **Round**
  - `fn round(self: Self) -> Self` - See [`Size3D::round`].
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(tuple: (T, T, T)) -> Self`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **Mul**
  - `fn mul(self: Self, scale: Scale<T, U1, U2>) -> <Self as >::Output`
- **From**
  - `fn from(v: Vector3D<T, U>) -> Self`



## euclid::size::size2

*Function*

Shorthand for `Size2D::new(w, h)`.

```rust
fn size2<T, U>(w: T, h: T) -> Size2D<T, U>
```



## euclid::size::size3

*Function*

Shorthand for `Size3D::new(w, h, d)`.

```rust
fn size3<T, U>(w: T, h: T, d: T) -> Size3D<T, U>
```



