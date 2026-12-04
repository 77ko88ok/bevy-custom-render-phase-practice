**euclid > vector**

# Module: vector

## Contents

**Structs**

- [`BoolVector2D`](#boolvector2d) - A 2d vector of booleans, useful for component-wise logic operations.
- [`BoolVector3D`](#boolvector3d) - A 3d vector of booleans, useful for component-wise logic operations.
- [`Vector2D`](#vector2d) - A 2d Vector tagged with a unit.
- [`Vector3D`](#vector3d) - A 3d Vector tagged with a unit.

**Functions**

- [`bvec2`](#bvec2) - Shorthand for `BoolVector2D { x, y }`.
- [`bvec3`](#bvec3) - Shorthand for `BoolVector3D { x, y, z }`.
- [`vec2`](#vec2) - Convenience constructor.
- [`vec3`](#vec3) - Convenience constructor.

---

## euclid::vector::BoolVector2D

*Struct*

A 2d vector of booleans, useful for component-wise logic operations.

**Fields:**
- `x: bool`
- `y: bool`

**Methods:**

- `fn all(self: Self) -> bool` - Returns `true` if all components are `true` and `false` otherwise.
- `fn any(self: Self) -> bool` - Returns `true` if any component are `true` and `false` otherwise.
- `fn none(self: Self) -> bool` - Returns `true` if all components are `false` and `false` otherwise. Negation of `any()`.
- `fn and(self: Self, other: Self) -> Self` - Returns new vector with by-component AND operation applied.
- `fn or(self: Self, other: Self) -> Self` - Returns new vector with by-component OR operation applied.
- `fn not(self: Self) -> Self` - Returns new vector with results of negation operation on each component.
- `fn select_point<T, U>(self: Self, a: Point2D<T, U>, b: Point2D<T, U>) -> Point2D<T, U>` - Returns point, each component of which or from `a`, or from `b` depending on truly value
- `fn select_vector<T, U>(self: Self, a: Vector2D<T, U>, b: Vector2D<T, U>) -> Vector2D<T, U>` - Returns vector, each component of which or from `a`, or from `b` depending on truly value
- `fn select_size<T, U>(self: Self, a: Size2D<T, U>, b: Size2D<T, U>) -> Size2D<T, U>` - Returns size, each component of which or from `a`, or from `b` depending on truly value

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## euclid::vector::BoolVector3D

*Struct*

A 3d vector of booleans, useful for component-wise logic operations.

**Fields:**
- `x: bool`
- `y: bool`
- `z: bool`

**Methods:**

- `fn all(self: Self) -> bool` - Returns `true` if all components are `true` and `false` otherwise.
- `fn any(self: Self) -> bool` - Returns `true` if any component are `true` and `false` otherwise.
- `fn none(self: Self) -> bool` - Returns `true` if all components are `false` and `false` otherwise. Negation of `any()`.
- `fn and(self: Self, other: Self) -> Self` - Returns new vector with by-component AND operation applied.
- `fn or(self: Self, other: Self) -> Self` - Returns new vector with by-component OR operation applied.
- `fn not(self: Self) -> Self` - Returns new vector with results of negation operation on each component.
- `fn select_point<T, U>(self: Self, a: Point3D<T, U>, b: Point3D<T, U>) -> Point3D<T, U>` - Returns point, each component of which or from `a`, or from `b` depending on truly value
- `fn select_vector<T, U>(self: Self, a: Vector3D<T, U>, b: Vector3D<T, U>) -> Vector3D<T, U>` - Returns vector, each component of which or from `a`, or from `b` depending on truly value
- `fn select_size<T, U>(self: Self, a: Size3D<T, U>, b: Size3D<T, U>) -> Size3D<T, U>` - Returns size, each component of which or from `a`, or from `b` depending on truly value
- `fn xy(self: Self) -> BoolVector2D` - Returns a 2d vector using this vector's x and y coordinates.
- `fn xz(self: Self) -> BoolVector2D` - Returns a 2d vector using this vector's x and z coordinates.
- `fn yz(self: Self) -> BoolVector2D` - Returns a 2d vector using this vector's y and z coordinates.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## euclid::vector::Vector2D

*Struct*

A 2d Vector tagged with a unit.

**Generic Parameters:**
- T
- U

**Fields:**
- `x: T` - The `x` (traditionally, horizontal) coordinate.
- `y: T` - The `y` (traditionally, vertical) coordinate.

**Methods:**

- `fn zero() -> Self` - Constructor, setting all components to zero.
- `fn one() -> Self` - Constructor, setting all components to one.
- `fn new(x: T, y: T) -> Self` - Constructor taking scalar values directly.
- `fn splat(v: T) -> Self` - Constructor setting all components to the same value.
- `fn from_lengths(x: Length<T, U>, y: Length<T, U>) -> Self` - Constructor taking properly  Lengths instead of scalar values.
- `fn from_untyped(p: Vector2D<T, UnknownUnit>) -> Self` - Tag a unit-less value with units.
- `fn map<V, F>(self: Self, f: F) -> Vector2D<V, U>` - Apply the function `f` to each component of this vector.
- `fn zip<V, F>(self: Self, rhs: Self, f: F) -> Vector2D<V, U>` - Apply the function `f` to each pair of components of this point and `rhs`.
- `fn abs(self: Self) -> Self` - Computes the vector with absolute values of each component.
- `fn dot(self: Self, other: Self) -> T` - Dot product.
- `fn cross(self: Self, other: Self) -> T` - Returns the norm of the cross product [self.x, self.y, 0] x [other.x, other.y, 0].
- `fn component_mul(self: Self, other: Self) -> Self` - Returns the component-wise multiplication of the two vectors.
- `fn component_div(self: Self, other: Self) -> Self` - Returns the component-wise division of the two vectors.
- `fn extend(self: Self, z: T) -> Vector3D<T, U>` - Create a 3d vector from this one, using the specified z value.
- `fn to_point(self: Self) -> Point2D<T, U>` - Cast this vector into a point.
- `fn yx(self: Self) -> Self` - Swap x and y.
- `fn to_size(self: Self) -> Size2D<T, U>` - Cast this vector into a size.
- `fn to_untyped(self: Self) -> Vector2D<T, UnknownUnit>` - Drop the units, preserving only the numeric value.
- `fn cast_unit<V>(self: Self) -> Vector2D<T, V>` - Cast the unit.
- `fn to_array(self: Self) -> [T; 2]` - Cast into an array with x and y.
- `fn to_tuple(self: Self) -> (T, T)` - Cast into a tuple with x and y.
- `fn to_3d(self: Self) -> Vector3D<T, U>` - Convert into a 3d vector with `z` coordinate equals to `T::zero()`.
- `fn round(self: Self) -> Self` - Rounds each component to the nearest integer value.
- `fn ceil(self: Self) -> Self` - Rounds each component to the smallest integer equal or greater than the original value.
- `fn floor(self: Self) -> Self` - Rounds each component to the biggest integer equal or lower than the original value.
- `fn to_transform(self: Self) -> Transform2D<T, U, U>` - Creates translation by this vector in vector units.
- `fn square_length(self: Self) -> T` - Returns the vector's length squared.
- `fn project_onto_vector(self: Self, onto: Self) -> Self` - Returns this vector projected onto another one.
- `fn lerp(self: Self, other: Self, t: T) -> Self` - Linearly interpolate each component between this vector and another vector.
- `fn reflect(self: Self, normal: Self) -> Self` - Returns a reflection vector using an incident ray and a surface normal.
- `fn cast<NewT>(self: Self) -> Vector2D<NewT, U>` - Cast from one numeric representation to another, preserving the units.
- `fn try_cast<NewT>(self: Self) -> Option<Vector2D<NewT, U>>` - Fallible cast from one numeric representation to another, preserving the units.
- `fn to_f32(self: Self) -> Vector2D<f32, U>` - Cast into an `f32` vector.
- `fn to_f64(self: Self) -> Vector2D<f64, U>` - Cast into an `f64` vector.
- `fn to_usize(self: Self) -> Vector2D<usize, U>` - Cast into an `usize` vector, truncating decimals if any.
- `fn to_isize(self: Self) -> Vector2D<isize, U>` - Cast into an `isize` vector, truncating decimals if any.
- `fn to_u32(self: Self) -> Vector2D<u32, U>` - Cast into an `u32` vector, truncating decimals if any.
- `fn to_i32(self: Self) -> Vector2D<i32, U>` - Cast into an i32 vector, truncating decimals if any.
- `fn to_i64(self: Self) -> Vector2D<i64, U>` - Cast into an i64 vector, truncating decimals if any.
- `fn min(self: Self, other: Self) -> Self` - Returns the vector each component of which are minimum of this vector and another.
- `fn max(self: Self, other: Self) -> Self` - Returns the vector each component of which are maximum of this vector and another.
- `fn clamp(self: Self, start: Self, end: Self) -> Self` - Returns the vector each component of which is clamped by corresponding
- `fn greater_than(self: Self, other: Self) -> BoolVector2D` - Returns vector with results of "greater than" operation on each component.
- `fn lower_than(self: Self, other: Self) -> BoolVector2D` - Returns vector with results of "lower than" operation on each component.
- `fn equal(self: Self, other: Self) -> BoolVector2D` - Returns vector with results of "equal" operation on each component.
- `fn not_equal(self: Self, other: Self) -> BoolVector2D` - Returns vector with results of "not equal" operation on each component.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Div**
  - `fn div(self: Self, scale: T) -> <Self as >::Output`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)`
- **From**
  - `fn from(s: Size2D<T, U>) -> Self`
- **Mul**
  - `fn mul(self: Self, scale: T) -> <Self as >::Output`
- **Hash**
  - `fn hash<H>(self: &Self, h: & mut H)`
- **Zero**
  - `fn zero() -> Self` - Constructor, setting all components to zero.
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: Self)`
- **From**
  - `fn from([x, y]: [T; 2]) -> Self`
- **Sub**
  - `fn sub(self: Self, other: Self) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **DivAssign**
  - `fn div_assign(self: & mut Self, scale: Scale<T, U, U>)`
- **Default**
  - `fn default() -> Self`
- **From**
  - `fn from(tuple: (T, T)) -> Self`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, scale: Scale<T, U, U>)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, scale: T)`
- **Neg**
  - `fn neg(self: Self) -> <Self as >::Output`
- **Div**
  - `fn div(self: Self, scale: Scale<T, U1, U2>) -> <Self as >::Output`
- **Add**
  - `fn add(self: Self, other: Self) -> <Self as >::Output`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, scale: T)`
- **Ceil**
  - `fn ceil(self: Self) -> Self` - See [`Vector2D::ceil`].
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Floor**
  - `fn floor(self: Self) -> Self` - See [`Vector2D::floor`].
- **From**
  - `fn from(t: Translation2D<T, Src, Dst>) -> Self`
- **Add**
  - `fn add(self: Self, other: &Self) -> <Self as >::Output`
- **Mul**
  - `fn mul(self: Self, scale: Scale<T, U1, U2>) -> <Self as >::Output`
- **Round**
  - `fn round(self: Self) -> Self` - See [`Vector2D::round`].



## euclid::vector::Vector3D

*Struct*

A 3d Vector tagged with a unit.

**Generic Parameters:**
- T
- U

**Fields:**
- `x: T` - The `x` (traditionally, horizontal) coordinate.
- `y: T` - The `y` (traditionally, vertical) coordinate.
- `z: T` - The `z` (traditionally, depth) coordinate.

**Methods:**

- `fn cross(self: Self, other: Self) -> Self` - Cross product.
- `fn component_mul(self: Self, other: Self) -> Self` - Returns the component-wise multiplication of the two vectors.
- `fn component_div(self: Self, other: Self) -> Self` - Returns the component-wise division of the two vectors.
- `fn to_point(self: Self) -> Point3D<T, U>` - Cast this vector into a point.
- `fn xy(self: Self) -> Vector2D<T, U>` - Returns a 2d vector using this vector's x and y coordinates
- `fn xz(self: Self) -> Vector2D<T, U>` - Returns a 2d vector using this vector's x and z coordinates
- `fn yz(self: Self) -> Vector2D<T, U>` - Returns a 2d vector using this vector's x and z coordinates
- `fn to_array(self: Self) -> [T; 3]` - Cast into an array with x, y and z.
- `fn to_array_4d(self: Self) -> [T; 4]` - Cast into an array with x, y, z and 0.
- `fn to_tuple(self: Self) -> (T, T, T)` - Cast into a tuple with x, y and z.
- `fn to_tuple_4d(self: Self) -> (T, T, T, T)` - Cast into a tuple with x, y, z and 0.
- `fn to_untyped(self: Self) -> Vector3D<T, UnknownUnit>` - Drop the units, preserving only the numeric value.
- `fn cast_unit<V>(self: Self) -> Vector3D<T, V>` - Cast the unit.
- `fn to_2d(self: Self) -> Vector2D<T, U>` - Convert into a 2d vector.
- `fn round(self: Self) -> Self` - Rounds each component to the nearest integer value.
- `fn ceil(self: Self) -> Self` - Rounds each component to the smallest integer equal or greater than the original value.
- `fn floor(self: Self) -> Self` - Rounds each component to the biggest integer equal or lower than the original value.
- `fn to_transform(self: Self) -> Transform3D<T, U, U>` - Creates translation by this vector in vector units
- `fn zero() -> Self` - Constructor, setting all components to zero.
- `fn one() -> Self` - Constructor, setting all components to one.
- `fn new(x: T, y: T, z: T) -> Self` - Constructor taking scalar values directly.
- `fn splat(v: T) -> Self` - Constructor setting all components to the same value.
- `fn from_lengths(x: Length<T, U>, y: Length<T, U>, z: Length<T, U>) -> Vector3D<T, U>` - Constructor taking properly  Lengths instead of scalar values.
- `fn from_untyped(p: Vector3D<T, UnknownUnit>) -> Self` - Tag a unitless value with units.
- `fn map<V, F>(self: Self, f: F) -> Vector3D<V, U>` - Apply the function `f` to each component of this vector.
- `fn zip<V, F>(self: Self, rhs: Self, f: F) -> Vector3D<V, U>` - Apply the function `f` to each pair of components of this point and `rhs`.
- `fn abs(self: Self) -> Self` - Computes the vector with absolute values of each component.
- `fn dot(self: Self, other: Self) -> T` - Dot product.
- `fn square_length(self: Self) -> T` - Returns the vector's length squared.
- `fn project_onto_vector(self: Self, onto: Self) -> Self` - Returns this vector projected onto another one.
- `fn lerp(self: Self, other: Self, t: T) -> Self` - Linearly interpolate each component between this vector and another vector.
- `fn reflect(self: Self, normal: Self) -> Self` - Returns a reflection vector using an incident ray and a surface normal.
- `fn cast<NewT>(self: Self) -> Vector3D<NewT, U>` - Cast from one numeric representation to another, preserving the units.
- `fn try_cast<NewT>(self: Self) -> Option<Vector3D<NewT, U>>` - Fallible cast from one numeric representation to another, preserving the units.
- `fn to_f32(self: Self) -> Vector3D<f32, U>` - Cast into an `f32` vector.
- `fn to_f64(self: Self) -> Vector3D<f64, U>` - Cast into an `f64` vector.
- `fn to_usize(self: Self) -> Vector3D<usize, U>` - Cast into an `usize` vector, truncating decimals if any.
- `fn to_isize(self: Self) -> Vector3D<isize, U>` - Cast into an `isize` vector, truncating decimals if any.
- `fn to_u32(self: Self) -> Vector3D<u32, U>` - Cast into an `u32` vector, truncating decimals if any.
- `fn to_i32(self: Self) -> Vector3D<i32, U>` - Cast into an `i32` vector, truncating decimals if any.
- `fn to_i64(self: Self) -> Vector3D<i64, U>` - Cast into an `i64` vector, truncating decimals if any.
- `fn min(self: Self, other: Self) -> Self` - Returns the vector each component of which are minimum of this vector and another.
- `fn max(self: Self, other: Self) -> Self` - Returns the vector each component of which are maximum of this vector and another.
- `fn clamp(self: Self, start: Self, end: Self) -> Self` - Returns the vector each component of which is clamped by corresponding
- `fn greater_than(self: Self, other: Self) -> BoolVector3D` - Returns vector with results of "greater than" operation on each component.
- `fn lower_than(self: Self, other: Self) -> BoolVector3D` - Returns vector with results of "lower than" operation on each component.
- `fn equal(self: Self, other: Self) -> BoolVector3D` - Returns vector with results of "equal" operation on each component.
- `fn not_equal(self: Self, other: Self) -> BoolVector3D` - Returns vector with results of "not equal" operation on each component.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ceil**
  - `fn ceil(self: Self) -> Self` - See [`Vector3D::ceil`].
- **Mul**
  - `fn mul(self: Self, scale: T) -> <Self as >::Output`
- **Hash**
  - `fn hash<H>(self: &Self, h: & mut H)`
- **Floor**
  - `fn floor(self: Self) -> Self` - See [`Vector3D::floor`].
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: Self)`
- **From**
  - `fn from(t: Translation3D<T, Src, Dst>) -> Self`
- **Round**
  - `fn round(self: Self) -> Self` - See [`Vector3D::round`].
- **From**
  - `fn from([x, y, z]: [T; 3]) -> Self`
- **Sub**
  - `fn sub(self: Self, other: Self) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DivAssign**
  - `fn div_assign(self: & mut Self, scale: Scale<T, U, U>)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, scale: Scale<T, U, U>)`
- **Default**
  - `fn default() -> Self`
- **Div**
  - `fn div(self: Self, scale: Scale<T, U1, U2>) -> <Self as >::Output`
- **From**
  - `fn from(tuple: (T, T, T)) -> Self`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **DivAssign**
  - `fn div_assign(self: & mut Self, scale: T)`
- **Neg**
  - `fn neg(self: Self) -> <Self as >::Output`
- **Mul**
  - `fn mul(self: Self, scale: Scale<T, U1, U2>) -> <Self as >::Output`
- **Add**
  - `fn add(self: Self, other: Self) -> <Self as >::Output`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, scale: T)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Add**
  - `fn add(self: Self, other: &Self) -> <Self as >::Output`
- **Div**
  - `fn div(self: Self, scale: T) -> <Self as >::Output`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)`
- **Zero**
  - `fn zero() -> Self` - Constructor, setting all components to zero.



## euclid::vector::bvec2

*Function*

Shorthand for `BoolVector2D { x, y }`.

```rust
fn bvec2(x: bool, y: bool) -> BoolVector2D
```



## euclid::vector::bvec3

*Function*

Shorthand for `BoolVector3D { x, y, z }`.

```rust
fn bvec3(x: bool, y: bool, z: bool) -> BoolVector3D
```



## euclid::vector::vec2

*Function*

Convenience constructor.

```rust
fn vec2<T, U>(x: T, y: T) -> Vector2D<T, U>
```



## euclid::vector::vec3

*Function*

Convenience constructor.

```rust
fn vec3<T, U>(x: T, y: T, z: T) -> Vector3D<T, U>
```



