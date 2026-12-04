**zeno > geometry**

# Module: geometry

## Contents

**Structs**

- [`Angle`](#angle) - Represents an angle in degrees or radians.
- [`Bounds`](#bounds) - Axis-aligned bounding box.
- [`Placement`](#placement) - Describes the offset and dimensions of a rendered mask.
- [`Transform`](#transform) - Two dimensional transformation matrix.
- [`Vector`](#vector) - Two dimensional vector.

**Enums**

- [`Origin`](#origin) - The origin of the coordinate system for rendering.

**Type Aliases**

- [`Point`](#point) - Alias for vector to distinguish intended use.

---

## zeno::geometry::Angle

*Struct*

Represents an angle in degrees or radians.

**Tuple Struct**: `()`

**Methods:**

- `fn from_degrees(degrees: f32) -> Self` - Creates a new angle from degrees.
- `fn from_radians(radians: f32) -> Self` - Creates a new angle from radians.
- `fn from_gradians(gradians: f32) -> Self` - Creates a new angle from gradians.
- `fn from_turns(turns: f32) -> Self` - Creates a new angle from turns.
- `fn to_radians(self: Self) -> f32` - Returns the angle in radians.
- `fn to_degrees(self: Self) -> f32` - Returns the angle in degrees.

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## zeno::geometry::Bounds

*Struct*

Axis-aligned bounding box.

**Fields:**
- `min: Point`
- `max: Point`

**Methods:**

- `fn new(min: Point, max: Point) -> Self` - Creates a new bounding box from minimum and maximum points.
- `fn from_points<I>(points: I) -> Self` - Creates a new bounding box from a sequence of points.
- `fn is_empty(self: &Self) -> bool` - Returns true if the bounding box is empty.
- `fn width(self: &Self) -> f32` - Returns the width of the bounding box.
- `fn height(self: &Self) -> f32` - Returns the height of the bounding box.
- `fn contains<impl Into<Point>>(self: &Self, point: impl Trait) -> bool` - Returns true if the box contains the specified point.

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## zeno::geometry::Origin

*Enum*

The origin of the coordinate system for rendering.

**Variants:**
- `TopLeft` - Origin (0, 0) at the top left of the image.
- `BottomLeft` - Origin (0, 0) at the bottom left of the image.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## zeno::geometry::Placement

*Struct*

Describes the offset and dimensions of a rendered mask.

**Fields:**
- `left: i32` - Horizontal offset with respect to the origin specified when computing
- `top: i32` - Vertical offset with respect to the origin specified when computing
- `width: u32` - Width in pixels.
- `height: u32` - Height in pixels.

**Methods:**

- `fn compute<impl Into<Vector>>(origin: Origin, offset: impl Trait, bounds: &Bounds) -> (Vector, Placement)` - Given an origin, offset and bounding box, computes the resulting offset

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## zeno::geometry::Point

*Type Alias*: `Vector`

Alias for vector to distinguish intended use.



## zeno::geometry::Transform

*Struct*

Two dimensional transformation matrix.

**Fields:**
- `xx: f32`
- `xy: f32`
- `yx: f32`
- `yy: f32`
- `x: f32`
- `y: f32`

**Methods:**

- `fn new(xx: f32, xy: f32, yx: f32, yy: f32, x: f32, y: f32) -> Self` - Creates a new transform.
- `fn translation(x: f32, y: f32) -> Self` - Creates a translation transform.
- `fn rotation(angle: Angle) -> Self` - Creates a rotation transform.
- `fn rotation_about<impl Into<Point>>(point: impl Trait, angle: Angle) -> Self` - Creates a rotation transform around a point.
- `fn scale(x: f32, y: f32) -> Self` - Creates a scale transform.
- `fn skew(x: Angle, y: Angle) -> Self` - Creates a skew transform.
- `fn then(self: &Self, other: &Transform) -> Self` - Returns a new transform that represents the application of this transform
- `fn pre_translate(self: &Self, x: f32, y: f32) -> Self` - Returns a new transform that represents a translation followed by this
- `fn then_translate(self: &Self, x: f32, y: f32) -> Self` - Returns a new transform that represents this transform followed by a
- `fn pre_rotate(self: &Self, angle: Angle) -> Self` - Returns a new transform that represents a rotation followed by this
- `fn then_rotate(self: &Self, angle: Angle) -> Self` - Returns a new transform that represents this transform followed by a
- `fn pre_scale(self: &Self, x: f32, y: f32) -> Self` - Returns a new transform that represents a scale followed by this
- `fn then_scale(self: &Self, x: f32, y: f32) -> Self` - Returns a new transform that represents this transform followed by a
- `fn determinant(self: &Self) -> f32` - Returns the determinant of the transform.
- `fn invert(self: &Self) -> Option<Transform>` - Returns the inverse of the transform, if any.
- `fn transform_point(self: &Self, point: Point) -> Point` - Returns the result of applying this transform to a point.
- `fn transform_vector(self: &Self, vector: Vector) -> Vector` - Returns the result of applying this transform to a vector.

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## zeno::geometry::Vector

*Struct*

Two dimensional vector.

**Fields:**
- `x: f32`
- `y: f32`

**Methods:**

- `fn new(x: f32, y: f32) -> Self` - Creates a new vector with the specified coordinates.
- `fn length(self: Self) -> f32` - Returns the length of the vector.
- `fn length_squared(self: Self) -> f32` - Returns the squared length of the vector.
- `fn distance_to(self: Self, other: Self) -> f32` - Returns the distance between two points.
- `fn dot(self: Self, other: Self) -> f32` - Computes the dot product of two vectors.
- `fn cross(self: Self, other: Self) -> f32` - Computes the cross product of two vectors.
- `fn normalize(self: Self) -> Self` - Returns a normalized copy of the vector.
- `fn ceil(self: Self) -> Self` - Returns a new vector containing the smallest integer values greater than
- `fn floor(self: Self) -> Self` - Returns a new vector containing the largest integer values less than
- `fn angle_to(self: Self, other: Self) -> Angle` - Returns the angle to the specified vector.
- `fn nearly_eq(self: Self, other: Vector) -> bool` - Returns true if this vector is approximately equal to other using a
- `fn nearly_eq_by(self: Self, other: Vector, epsilon: f32) -> bool` - Returns true if this vector is approximately equal to other using

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Mul**
  - `fn mul(self: Self, rhs: f32) -> Self`
- **From**
  - `fn from(x: i32) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: Self) -> Self`
- **From**
  - `fn from(x: f32) -> Self`
- **From**
  - `fn from(v: (i32, f32)) -> Self`
- **Sub**
  - `fn sub(self: Self, rhs: Self) -> Self`
- **From**
  - `fn from(v: (f32, i32)) -> Self`
- **From**
  - `fn from(v: (i32, i32)) -> Self`
- **Add**
  - `fn add(self: Self, rhs: Self) -> Self`
- **From**
  - `fn from(v: (f32, f32)) -> Self`
- **From**
  - `fn from(v: [i32; 2]) -> Self`
- **From**
  - `fn from(v: [f32; 2]) -> Self`
- **Div**
  - `fn div(self: Self, rhs: f32) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Div**
  - `fn div(self: Self, rhs: Self) -> Self`



