**accesskit > geometry**

# Module: geometry

## Contents

**Structs**

- [`Affine`](#affine) - A 2D affine transform. Derived from [kurbo](https://github.com/linebender/kurbo).
- [`Point`](#point) - A 2D point. Derived from [kurbo](https://github.com/linebender/kurbo).
- [`Rect`](#rect) - A rectangle. Derived from [kurbo](https://github.com/linebender/kurbo).
- [`Size`](#size) - A 2D size. Derived from [kurbo](https://github.com/linebender/kurbo).
- [`Vec2`](#vec2) - A 2D vector. Derived from [kurbo](https://github.com/linebender/kurbo).

---

## accesskit::geometry::Affine

*Struct*

A 2D affine transform. Derived from [kurbo](https://github.com/linebender/kurbo).

**Tuple Struct**: `()`

**Methods:**

- `fn new(c: [f64; 6]) -> Affine` - Construct an affine transform from coefficients.
- `fn scale(s: f64) -> Affine` - An affine transform representing uniform scaling.
- `fn scale_non_uniform(s_x: f64, s_y: f64) -> Affine` - An affine transform representing non-uniform scaling
- `fn translate<V>(p: V) -> Affine` - An affine transform representing translation.
- `fn map_unit_square(rect: Rect) -> Affine` - Creates an affine transformation that takes the unit square to the given rectangle.
- `fn as_coeffs(self: Self) -> [f64; 6]` - Get the coefficients of the transform.
- `fn determinant(self: Self) -> f64` - Compute the determinant of this transform.
- `fn inverse(self: Self) -> Affine` - Compute the inverse transform.
- `fn transform_rect_bbox(self: Self, rect: Rect) -> Rect` - Compute the bounding box of a transformed rectangle.
- `fn is_finite(self: &Self) -> bool` - Is this map finite?
- `fn is_nan(self: &Self) -> bool` - Is this map NaN?

**Traits:** Copy

**Trait Implementations:**

- **MulAssign**
  - `fn mul_assign(self: & mut Self, other: Affine)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Mul**
  - `fn mul(self: Self, other: Point) -> Point`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Mul**
  - `fn mul(self: Self, other: Affine) -> Affine`
- **Default**
  - `fn default() -> Affine`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## accesskit::geometry::Point

*Struct*

A 2D point. Derived from [kurbo](https://github.com/linebender/kurbo).

**Fields:**
- `x: f64` - The x coordinate.
- `y: f64` - The y coordinate.

**Methods:**

- `fn new(x: f64, y: f64) -> Self` - Create a new `Point` with the provided `x` and `y` coordinates.
- `fn to_vec2(self: Self) -> Vec2` - Convert this point into a `Vec2`.

**Traits:** Copy

**Trait Implementations:**

- **Sub**
  - `fn sub(self: Self, other: Vec2) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Vec2)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, (x, y): (f64, f64))`
- **Sub**
  - `fn sub(self: Self, other: Point) -> Vec2`
- **AddAssign**
  - `fn add_assign(self: & mut Self, (x, y): (f64, f64))`
- **Add**
  - `fn add(self: Self, other: Vec2) -> Self`
- **Sub**
  - `fn sub(self: Self, (x, y): (f64, f64)) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: Vec2)`
- **From**
  - `fn from(v: (f64, f64)) -> Point`
- **Add**
  - `fn add(self: Self, (x, y): (f64, f64)) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## accesskit::geometry::Rect

*Struct*

A rectangle. Derived from [kurbo](https://github.com/linebender/kurbo).

**Fields:**
- `x0: f64` - The minimum x coordinate (left edge).
- `y0: f64` - The minimum y coordinate (top edge in y-down spaces).
- `x1: f64` - The maximum x coordinate (right edge).
- `y1: f64` - The maximum y coordinate (bottom edge in y-down spaces).

**Methods:**

- `fn new(x0: f64, y0: f64, x1: f64, y1: f64) -> Rect` - A new rectangle from minimum and maximum coordinates.
- `fn from_points<impl Into<Point>, impl Into<Point>>(p0: impl Trait, p1: impl Trait) -> Rect` - A new rectangle from two points.
- `fn from_origin_size<impl Into<Point>, impl Into<Size>>(origin: impl Trait, size: impl Trait) -> Rect` - A new rectangle from origin and size.
- `fn with_origin<impl Into<Point>>(self: Self, origin: impl Trait) -> Rect` - Create a new `Rect` with the same size as `self` and a new origin.
- `fn with_size<impl Into<Size>>(self: Self, size: impl Trait) -> Rect` - Create a new `Rect` with the same origin as `self` and a new size.
- `fn width(self: &Self) -> f64` - The width of the rectangle.
- `fn height(self: &Self) -> f64` - The height of the rectangle.
- `fn min_x(self: &Self) -> f64` - Returns the minimum value for the x-coordinate of the rectangle.
- `fn max_x(self: &Self) -> f64` - Returns the maximum value for the x-coordinate of the rectangle.
- `fn min_y(self: &Self) -> f64` - Returns the minimum value for the y-coordinate of the rectangle.
- `fn max_y(self: &Self) -> f64` - Returns the maximum value for the y-coordinate of the rectangle.
- `fn origin(self: &Self) -> Point` - The origin of the rectangle.
- `fn size(self: &Self) -> Size` - The size of the rectangle.
- `fn abs(self: &Self) -> Rect` - Take absolute value of width and height.
- `fn area(self: &Self) -> f64` - The area of the rectangle.
- `fn is_empty(self: &Self) -> bool` - Whether this rectangle has zero area.
- `fn contains(self: &Self, point: Point) -> bool` - Returns `true` if `point` lies within `self`.
- `fn union(self: &Self, other: Rect) -> Rect` - The smallest rectangle enclosing two rectangles.
- `fn union_pt(self: &Self, pt: Point) -> Rect` - Compute the union with one point.
- `fn intersect(self: &Self, other: Rect) -> Rect` - The intersection of two rectangles.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **From**
  - `fn from(params: (Point, Size)) -> Rect`
- **Add**
  - `fn add(self: Self, v: Vec2) -> Rect`
- **Sub**
  - `fn sub(self: Self, v: Vec2) -> Rect`
- **From**
  - `fn from(points: (Point, Point)) -> Rect`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## accesskit::geometry::Size

*Struct*

A 2D size. Derived from [kurbo](https://github.com/linebender/kurbo).

**Fields:**
- `width: f64` - The width.
- `height: f64` - The height.

**Methods:**

- `fn new(width: f64, height: f64) -> Self` - Create a new `Size` with the provided `width` and `height`.
- `fn to_vec2(self: Self) -> Vec2` - Convert this size into a [`Vec2`], with `width` mapped to `x` and `height`

**Traits:** Copy

**Trait Implementations:**

- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Size)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: Size)`
- **Sub**
  - `fn sub(self: Self, other: Size) -> Size`
- **Add**
  - `fn add(self: Self, other: Size) -> Size`
- **DivAssign**
  - `fn div_assign(self: & mut Self, other: f64)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, other: f64)`
- **Mul**
  - `fn mul(self: Self, other: f64) -> Size`
- **From**
  - `fn from(v: (f64, f64)) -> Size`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Div**
  - `fn div(self: Self, other: f64) -> Size`



## accesskit::geometry::Vec2

*Struct*

A 2D vector. Derived from [kurbo](https://github.com/linebender/kurbo).

This is intended primarily for a vector in the mathematical sense,
but it can be interpreted as a translation, and converted to and
from a point (vector relative to the origin) and size.

**Fields:**
- `x: f64` - The x-coordinate.
- `y: f64` - The y-coordinate.

**Methods:**

- `fn new(x: f64, y: f64) -> Vec2` - Create a new vector.
- `fn to_point(self: Self) -> Point` - Convert this vector into a `Point`.
- `fn to_size(self: Self) -> Size` - Convert this vector into a `Size`.

**Traits:** Copy

**Trait Implementations:**

- **Add**
  - `fn add(self: Self, other: Vec2) -> Vec2`
- **From**
  - `fn from(v: (f64, f64)) -> Vec2`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **DivAssign**
  - `fn div_assign(self: & mut Self, other: f64)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, other: f64)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Neg**
  - `fn neg(self: Self) -> Vec2`
- **Default**
  - `fn default() -> Self`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Vec2)`
- **Div**
  - `fn div(self: Self, other: f64) -> Vec2` - Note: division by a scalar is implemented by multiplying by the reciprocal.
- **Mul**
  - `fn mul(self: Self, other: f64) -> Vec2`
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: Vec2)`
- **Sub**
  - `fn sub(self: Self, other: Vec2) -> Vec2`



