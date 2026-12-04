**euclid > box3d**

# Module: box3d

## Contents

**Structs**

- [`Box3D`](#box3d) - An axis aligned 3D box represented by its minimum and maximum coordinates.

**Functions**

- [`box3d`](#box3d) - Shorthand for `Box3D::new(Point3D::new(x1, y1, z1), Point3D::new(x2, y2, z2))`.

---

## euclid::box3d::Box3D

*Struct*

An axis aligned 3D box represented by its minimum and maximum coordinates.

**Generic Parameters:**
- T
- U

**Fields:**
- `min: crate::point::Point3D<T, U>`
- `max: crate::point::Point3D<T, U>`

**Methods:**

- `fn is_negative(self: &Self) -> bool` - Returns `true` if the box has a negative volume.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the size is zero, negative or NaN.
- `fn intersects(self: &Self, other: &Self) -> bool`
- `fn contains(self: &Self, other: Point3D<T, U>) -> bool` - Returns `true` if this [`Box3D`] contains the point `p`.
- `fn contains_inclusive(self: &Self, other: Point3D<T, U>) -> bool` - Returns `true` if this [`Box3D`] contains the point `p`.
- `fn contains_box(self: &Self, other: &Self) -> bool` - Returns `true` if this box3d contains the interior of the other box3d. Always
- `fn lerp(self: &Self, other: Self, t: T) -> Self` - Linearly interpolate between this box3d and another box3d.
- `fn round(self: &Self) -> Self` - Return a box3d with edges rounded to integer coordinates, such that
- `fn from_points<I>(points: I) -> Self` - Returns the smallest box enclosing all of the provided points.
- `fn x_range(self: &Self) -> Range<T>`
- `fn y_range(self: &Self) -> Range<T>`
- `fn z_range(self: &Self) -> Range<T>`
- `fn to_untyped(self: &Self) -> Box3D<T, UnknownUnit>` - Drop the units, preserving only the numeric value.
- `fn from_untyped(c: &Box3D<T, UnknownUnit>) -> Box3D<T, U>` - Tag a unitless value with units.
- `fn cast_unit<V>(self: &Self) -> Box3D<T, V>` - Cast the unit
- `fn scale<S>(self: &Self, x: S, y: S, z: S) -> Self`
- `fn zero() -> Self` - Constructor, setting all sides to zero.
- `fn new(min: Point3D<T, U>, max: Point3D<T, U>) -> Self` - Constructor.
- `fn from_origin_and_size(origin: Point3D<T, U>, size: Size3D<T, U>) -> Self` - Constructor.
- `fn from_size(size: Size3D<T, U>) -> Self` - Creates a `Box3D` of the given size, at offset zero.
- `fn round_in(self: &Self) -> Self` - Return a box3d with faces/edges rounded to integer coordinates, such that
- `fn round_out(self: &Self) -> Self` - Return a box3d with faces/edges rounded to integer coordinates, such that
- `fn inflate(self: &Self, width: T, height: T, depth: T) -> Self` - Inflates the box by the specified sizes on each side respectively.
- `fn volume(self: &Self) -> T`
- `fn xy_area(self: &Self) -> T`
- `fn yz_area(self: &Self) -> T`
- `fn xz_area(self: &Self) -> T`
- `fn cast<NewT>(self: &Self) -> Box3D<NewT, U>` - Cast from one numeric representation to another, preserving the units.
- `fn try_cast<NewT>(self: &Self) -> Option<Box3D<NewT, U>>` - Fallible cast from one numeric representation to another, preserving the units.
- `fn to_f32(self: &Self) -> Box3D<f32, U>` - Cast into an `f32` box3d.
- `fn to_f64(self: &Self) -> Box3D<f64, U>` - Cast into an `f64` box3d.
- `fn to_usize(self: &Self) -> Box3D<usize, U>` - Cast into an `usize` box3d, truncating decimals if any.
- `fn to_u32(self: &Self) -> Box3D<u32, U>` - Cast into an `u32` box3d, truncating decimals if any.
- `fn to_i32(self: &Self) -> Box3D<i32, U>` - Cast into an `i32` box3d, truncating decimals if any.
- `fn to_i64(self: &Self) -> Box3D<i64, U>` - Cast into an `i64` box3d, truncating decimals if any.
- `fn center(self: &Self) -> Point3D<T, U>`
- `fn size(self: &Self) -> Size3D<T, U>`
- `fn width(self: &Self) -> T`
- `fn height(self: &Self) -> T`
- `fn depth(self: &Self) -> T`
- `fn to_non_empty(self: &Self) -> Option<Self>`
- `fn intersection(self: &Self, other: &Self) -> Option<Self>`
- `fn intersection_unchecked(self: &Self, other: &Self) -> Self`
- `fn union(self: &Self, other: &Self) -> Self` - Computes the union of two boxes.
- `fn translate(self: &Self, by: Vector3D<T, U>) -> Self` - Returns the same box3d, translated by a vector.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Mul**
  - `fn mul(self: Self, scale: T) -> <Self as >::Output`
- **From**
  - `fn from(b: Size3D<T, U>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DivAssign**
  - `fn div_assign(self: & mut Self, scale: Scale<T, U, U>)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, scale: Scale<T, U, U>)`
- **Div**
  - `fn div(self: Self, scale: Scale<T, U1, U2>) -> <Self as >::Output`
- **DivAssign**
  - `fn div_assign(self: & mut Self, scale: T)`
- **Mul**
  - `fn mul(self: Self, scale: Scale<T, U1, U2>) -> <Self as >::Output`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, scale: T)`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Div**
  - `fn div(self: Self, scale: T) -> <Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, h: & mut H)`



## euclid::box3d::box3d

*Function*

Shorthand for `Box3D::new(Point3D::new(x1, y1, z1), Point3D::new(x2, y2, z2))`.

```rust
fn box3d<T, U>(min_x: T, min_y: T, min_z: T, max_x: T, max_y: T, max_z: T) -> Box3D<T, U>
```



