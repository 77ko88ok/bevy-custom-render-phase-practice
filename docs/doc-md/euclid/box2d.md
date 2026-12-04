**euclid > box2d**

# Module: box2d

## Contents

**Structs**

- [`Box2D`](#box2d) - A 2d axis aligned rectangle represented by its minimum and maximum coordinates.

---

## euclid::box2d::Box2D

*Struct*

A 2d axis aligned rectangle represented by its minimum and maximum coordinates.

# Representation

This struct is similar to [`Rect`], but stores rectangle as two endpoints
instead of origin point and size. Such representation has several advantages over
[`Rect`] representation:
- Several operations are more efficient with `Box2D`, including [`intersection`],
  [`union`], and point-in-rect.
- The representation is less susceptible to overflow. With [`Rect`], computation
  of second point can overflow for a large range of values of origin and size.
  However, with `Box2D`, computation of [`size`] cannot overflow if the coordinates
  are signed and the resulting size is unsigned.

A known disadvantage of `Box2D` is that translating the rectangle requires translating
both points, whereas translating [`Rect`] only requires translating one point.

# Empty box

A box is considered empty (see [`is_empty`]) if any of the following is true:
- it's area is empty,
- it's area is negative (`min.x > max.x` or `min.y > max.y`),
- it contains NaNs.

[`intersection`]: Self::intersection
[`is_empty`]: Self::is_empty
[`union`]: Self::union
[`size`]: Self::size

**Generic Parameters:**
- T
- U

**Fields:**
- `min: crate::point::Point2D<T, U>`
- `max: crate::point::Point2D<T, U>`

**Methods:**

- `fn cast<NewT>(self: &Self) -> Box2D<NewT, U>` - Cast from one numeric representation to another, preserving the units.
- `fn try_cast<NewT>(self: &Self) -> Option<Box2D<NewT, U>>` - Fallible cast from one numeric representation to another, preserving the units.
- `fn to_f32(self: &Self) -> Box2D<f32, U>` - Cast into an `f32` box.
- `fn to_f64(self: &Self) -> Box2D<f64, U>` - Cast into an `f64` box.
- `fn to_usize(self: &Self) -> Box2D<usize, U>` - Cast into an `usize` box, truncating decimals if any.
- `fn to_u32(self: &Self) -> Box2D<u32, U>` - Cast into an `u32` box, truncating decimals if any.
- `fn to_i32(self: &Self) -> Box2D<i32, U>` - Cast into an `i32` box, truncating decimals if any.
- `fn to_i64(self: &Self) -> Box2D<i64, U>` - Cast into an `i64` box, truncating decimals if any.
- `fn center(self: &Self) -> Point2D<T, U>`
- `fn round_in(self: &Self) -> Self` - Return a box with faces/edges rounded to integer coordinates, such that
- `fn round_out(self: &Self) -> Self` - Return a box with faces/edges rounded to integer coordinates, such that
- `fn area(self: &Self) -> T`
- `fn new(min: Point2D<T, U>, max: Point2D<T, U>) -> Self` - Constructor.
- `fn from_origin_and_size(origin: Point2D<T, U>, size: Size2D<T, U>) -> Self` - Constructor.
- `fn from_size(size: Size2D<T, U>) -> Self` - Creates a `Box2D` of the given size, at offset zero.
- `fn x_range(self: &Self) -> Range<T>`
- `fn y_range(self: &Self) -> Range<T>`
- `fn to_untyped(self: &Self) -> Box2D<T, UnknownUnit>` - Drop the units, preserving only the numeric value.
- `fn from_untyped(c: &Box2D<T, UnknownUnit>) -> Box2D<T, U>` - Tag a unitless value with units.
- `fn cast_unit<V>(self: &Self) -> Box2D<T, V>` - Cast the unit
- `fn scale<S>(self: &Self, x: S, y: S) -> Self`
- `fn round(self: &Self) -> Self` - Return a box with edges rounded to integer coordinates, such that
- `fn is_negative(self: &Self) -> bool` - Returns `true` if the box has a negative area.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the size is zero, negative or NaN.
- `fn intersects(self: &Self, other: &Self) -> bool` - Returns `true` if the two boxes intersect.
- `fn contains(self: &Self, p: Point2D<T, U>) -> bool` - Returns `true` if this [`Box2D`] contains the point `p`.
- `fn contains_inclusive(self: &Self, p: Point2D<T, U>) -> bool` - Returns `true` if this box contains the point `p`.
- `fn contains_box(self: &Self, other: &Self) -> bool` - Returns `true` if this box contains the interior of the other box. Always
- `fn size(self: &Self) -> Size2D<T, U>`
- `fn set_size(self: & mut Self, size: Size2D<T, U>)` - Change the size of the box by adjusting the max endpoint
- `fn width(self: &Self) -> T`
- `fn height(self: &Self) -> T`
- `fn to_rect(self: &Self) -> Rect<T, U>`
- `fn to_non_empty(self: &Self) -> Option<Self>`
- `fn intersection(self: &Self, other: &Self) -> Option<Self>` - Computes the intersection of two boxes, returning `None` if the boxes do not intersect.
- `fn intersection_unchecked(self: &Self, other: &Self) -> Self` - Computes the intersection of two boxes without check whether they do intersect.
- `fn union(self: &Self, other: &Self) -> Self` - Computes the union of two boxes.
- `fn lerp(self: &Self, other: Self, t: T) -> Self` - Linearly interpolate between this box and another box.
- `fn translate(self: &Self, by: Vector2D<T, U>) -> Self` - Returns the same box, translated by a vector.
- `fn inflate(self: &Self, width: T, height: T) -> Self` - Inflates the box by the specified sizes on each side respectively.
- `fn inner_box(self: &Self, offsets: SideOffsets2D<T, U>) -> Self` - Calculate the size and position of an inner box.
- `fn outer_box(self: &Self, offsets: SideOffsets2D<T, U>) -> Self` - Calculate the b and position of an outer box.
- `fn from_points<I>(points: I) -> Self` - Returns the smallest box enclosing all of the provided points.
- `fn zero() -> Self` - Constructor, setting all sides to zero.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Div**
  - `fn div(self: Self, scale: Scale<T, U1, U2>) -> <Self as >::Output`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, scale: T)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Mul**
  - `fn mul(self: Self, scale: Scale<T, U1, U2>) -> <Self as >::Output`
- **From**
  - `fn from(r: Rect<T, U>) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, h: & mut H)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, scale: T)`
- **Mul**
  - `fn mul(self: Self, scale: T) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(b: Size2D<T, U>) -> Self`
- **Div**
  - `fn div(self: Self, scale: T) -> <Self as >::Output`
- **DivAssign**
  - `fn div_assign(self: & mut Self, scale: Scale<T, U, U>)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, scale: Scale<T, U, U>)`
- **Default**
  - `fn default() -> Self`



