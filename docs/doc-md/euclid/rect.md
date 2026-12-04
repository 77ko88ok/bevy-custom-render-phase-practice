**euclid > rect**

# Module: rect

## Contents

**Structs**

- [`Rect`](#rect) - A 2d Rectangle optionally tagged with a unit.

**Functions**

- [`rect`](#rect) - Shorthand for `Rect::new(Point2D::new(x, y), Size2D::new(w, h))`.

---

## euclid::rect::Rect

*Struct*

A 2d Rectangle optionally tagged with a unit.

# Representation

`Rect` is represented by an origin point and a size.

See [`Box2D`] for a rectangle represented by two endpoints.

# Empty rectangle

A rectangle is considered empty (see [`is_empty`]) if any of the following is true:
- it's area is empty,
- it's area is negative (`size.x < 0` or `size.y < 0`),
- it contains NaNs.

[`is_empty`]: Self::is_empty

**Generic Parameters:**
- T
- U

**Fields:**
- `origin: crate::point::Point2D<T, U>`
- `size: crate::size::Size2D<T, U>`

**Methods:**

- `fn union(self: &Self, other: &Self) -> Self`
- `fn outer_rect(self: &Self, offsets: SideOffsets2D<T, U>) -> Self` - Calculate the size and position of an outer rectangle.
- `fn to_untyped(self: &Self) -> Rect<T, UnknownUnit>` - Drop the units, preserving only the numeric value.
- `fn from_untyped(r: &Rect<T, UnknownUnit>) -> Rect<T, U>` - Tag a unitless value with units.
- `fn cast_unit<V>(self: &Self) -> Rect<T, V>` - Cast the unit
- `fn intersection(self: &Self, other: &Self) -> Option<Self>`
- `fn min(self: &Self) -> Point2D<T, U>`
- `fn max(self: &Self) -> Point2D<T, U>`
- `fn max_x(self: &Self) -> T`
- `fn min_x(self: &Self) -> T`
- `fn max_y(self: &Self) -> T`
- `fn min_y(self: &Self) -> T`
- `fn width(self: &Self) -> T`
- `fn height(self: &Self) -> T`
- `fn x_range(self: &Self) -> Range<T>`
- `fn y_range(self: &Self) -> Range<T>`
- `fn translate(self: &Self, by: Vector2D<T, U>) -> Self` - Returns the same rectangle, translated by a vector.
- `fn to_box2d(self: &Self) -> Box2D<T, U>`
- `fn round(self: &Self) -> Self` - Return a rectangle with edges rounded to integer coordinates, such that
- `fn round_in(self: &Self) -> Self` - Return a rectangle with edges rounded to integer coordinates, such that
- `fn round_out(self: &Self) -> Self` - Return a rectangle with edges rounded to integer coordinates, such that
- `fn center(self: &Self) -> Point2D<T, U>`
- `fn inner_rect(self: &Self, offsets: SideOffsets2D<T, U>) -> Self` - Calculate the size and position of an inner rectangle.
- `fn new(origin: Point2D<T, U>, size: Size2D<T, U>) -> Self` - Constructor.
- `fn contains(self: &Self, p: Point2D<T, U>) -> bool` - Returns `true` if this rectangle contains the point. Points are considered
- `fn intersects(self: &Self, other: &Self) -> bool`
- `fn zero() -> Self` - Constructor, setting all sides to zero.
- `fn from_size(size: Size2D<T, U>) -> Self` - Creates a rect of the given size, at offset zero.
- `fn area(self: &Self) -> T`
- `fn lerp(self: &Self, other: Self, t: T) -> Self` - Linearly interpolate between this rectangle and another rectangle.
- `fn contains_rect(self: &Self, rect: &Self) -> bool` - Returns `true` if this rectangle contains the interior of `rect`. Always
- `fn to_non_empty(self: &Self) -> Option<Self>`
- `fn scale<S>(self: &Self, x: S, y: S) -> Self`
- `fn from_points<I>(points: I) -> Self` - Returns the smallest rectangle defined by the top/bottom/left/right-most
- `fn inflate(self: &Self, width: T, height: T) -> Self`
- `fn is_empty(self: &Self) -> bool`
- `fn cast<NewT>(self: &Self) -> Rect<NewT, U>` - Cast from one numeric representation to another, preserving the units.
- `fn try_cast<NewT>(self: &Self) -> Option<Rect<NewT, U>>` - Fallible cast from one numeric representation to another, preserving the units.
- `fn to_f32(self: &Self) -> Rect<f32, U>` - Cast into an `f32` rectangle.
- `fn to_f64(self: &Self) -> Rect<f64, U>` - Cast into an `f64` rectangle.
- `fn to_usize(self: &Self) -> Rect<usize, U>` - Cast into an `usize` rectangle, truncating decimals if any.
- `fn to_u32(self: &Self) -> Rect<u32, U>` - Cast into an `u32` rectangle, truncating decimals if any.
- `fn to_u64(self: &Self) -> Rect<u64, U>` - Cast into an `u64` rectangle, truncating decimals if any.
- `fn to_i32(self: &Self) -> Rect<i32, U>` - Cast into an `i32` rectangle, truncating decimals if any.
- `fn to_i64(self: &Self) -> Rect<i64, U>` - Cast into an `i64` rectangle, truncating decimals if any.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Div**
  - `fn div(self: Self, scale: Scale<T, U1, U2>) -> <Self as >::Output`
- **DivAssign**
  - `fn div_assign(self: & mut Self, scale: T)`
- **Mul**
  - `fn mul(self: Self, scale: Scale<T, U1, U2>) -> <Self as >::Output`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, scale: T)`
- **Div**
  - `fn div(self: Self, scale: T) -> <Self as >::Output`
- **Default**
  - `fn default() -> Self`
- **Mul**
  - `fn mul(self: Self, scale: T) -> <Self as >::Output`
- **From**
  - `fn from(size: Size2D<T, U>) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, h: & mut H)`
- **From**
  - `fn from(b: Box2D<T, U>) -> Self`
- **DivAssign**
  - `fn div_assign(self: & mut Self, scale: Scale<T, U, U>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, scale: Scale<T, U, U>)`



## euclid::rect::rect

*Function*

Shorthand for `Rect::new(Point2D::new(x, y), Size2D::new(w, h))`.

```rust
fn rect<T, U>(x: T, y: T, w: T, h: T) -> Rect<T, U>
```



