**euclid > translation**

# Module: translation

## Contents

**Structs**

- [`Translation2D`](#translation2d) - A 2d transformation from a space to another that can only express translations.
- [`Translation3D`](#translation3d) - A 3d transformation from a space to another that can only express translations.

---

## euclid::translation::Translation2D

*Struct*

A 2d transformation from a space to another that can only express translations.

The main benefit of this type over a [`Vector2D`] is the ability to cast
between source and destination spaces.

Example:

```
use euclid::{Translation2D, Point2D, point2};
struct ParentSpace;
struct ChildSpace;
type ScrollOffset = Translation2D<i32, ParentSpace, ChildSpace>;
type ParentPoint = Point2D<i32, ParentSpace>;
type ChildPoint = Point2D<i32, ChildSpace>;

let scrolling = ScrollOffset::new(0, 100);
let p1: ParentPoint = point2(0, 0);
let p2: ChildPoint = scrolling.transform_point(p1);
```


**Generic Parameters:**
- T
- Src
- Dst

**Fields:**
- `x: T`
- `y: T`

**Methods:**

- `fn cast<NewT>(self: Self) -> Translation2D<NewT, Src, Dst>` - Cast from one numeric representation to another, preserving the units.
- `fn try_cast<NewT>(self: Self) -> Option<Translation2D<NewT, Src, Dst>>` - Fallible cast from one numeric representation to another, preserving the units.
- `fn to_f32(self: Self) -> Translation2D<f32, Src, Dst>` - Cast into an `f32` vector.
- `fn to_f64(self: Self) -> Translation2D<f64, Src, Dst>` - Cast into an `f64` vector.
- `fn to_usize(self: Self) -> Translation2D<usize, Src, Dst>` - Cast into an `usize` vector, truncating decimals if any.
- `fn to_u32(self: Self) -> Translation2D<u32, Src, Dst>` - Cast into an `u32` vector, truncating decimals if any.
- `fn to_i32(self: Self) -> Translation2D<i32, Src, Dst>` - Cast into an i32 vector, truncating decimals if any.
- `fn to_i64(self: Self) -> Translation2D<i64, Src, Dst>` - Cast into an i64 vector, truncating decimals if any.
- `fn new(x: T, y: T) -> Self`
- `fn splat(v: T) -> Self`
- `fn identity() -> Self` - Creates no-op translation (both `x` and `y` is `zero()`).
- `fn is_identity(self: &Self) -> bool` - Check if translation does nothing (both x and y is `zero()`).
- `fn transform_size(self: &Self, s: Size2D<T, Src>) -> Size2D<T, Dst>` - No-op, just cast the unit.
- `fn to_vector(self: &Self) -> Vector2D<T, Src>` - Cast into a 2D vector.
- `fn to_array(self: &Self) -> [T; 2]` - Cast into an array with x and y.
- `fn to_tuple(self: &Self) -> (T, T)` - Cast into a tuple with x and y.
- `fn to_untyped(self: &Self) -> Translation2D<T, UnknownUnit, UnknownUnit>` - Drop the units, preserving only the numeric value.
- `fn from_untyped(t: &Translation2D<T, UnknownUnit, UnknownUnit>) -> Self` - Tag a unitless value with units.
- `fn to_transform(self: &Self) -> Transform2D<T, Src, Dst>` - Returns the matrix representation of this translation.
- `fn transform_point(self: &Self, p: Point2D<T, Src>) -> Point2D<<T as >::Output, Dst>` - Translate a point and cast its unit.
- `fn transform_rect(self: &Self, r: &Rect<T, Src>) -> Rect<<T as >::Output, Dst>` - Translate a rectangle and cast its unit.
- `fn transform_box(self: &Self, r: &Box2D<T, Src>) -> Box2D<<T as >::Output, Dst>` - Translate a 2D box and cast its unit.
- `fn inverse(self: &Self) -> Translation2D<<T as >::Output, Dst, Src>` - Return the inverse transformation.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(v: Vector2D<T, Src>) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Translation2D<T, Dst, Dst>)`
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: Translation2D<T, Dst, Dst>)`
- **Default**
  - `fn default() -> Self`
- **Sub**
  - `fn sub(self: Self, other: Translation2D<T, Dst1, Dst2>) -> <Self as >::Output`
- **Hash**
  - `fn hash<H>(self: &Self, h: & mut H)`
- **Add**
  - `fn add(self: Self, other: Translation2D<T, Dst1, Dst2>) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## euclid::translation::Translation3D

*Struct*

A 3d transformation from a space to another that can only express translations.

The main benefit of this type over a [`Vector3D`] is the ability to cast
between source and destination spaces.

**Generic Parameters:**
- T
- Src
- Dst

**Fields:**
- `x: T`
- `y: T`
- `z: T`

**Methods:**

- `fn new(x: T, y: T, z: T) -> Self`
- `fn splat(v: T) -> Self`
- `fn identity() -> Self` - Creates no-op translation (`x`, `y` and `z` is `zero()`).
- `fn is_identity(self: &Self) -> bool` - Check if translation does nothing (`x`, `y` and `z` is `zero()`).
- `fn transform_size(self: Self, s: Size2D<T, Src>) -> Size2D<T, Dst>` - No-op, just cast the unit.
- `fn cast<NewT>(self: Self) -> Translation3D<NewT, Src, Dst>` - Cast from one numeric representation to another, preserving the units.
- `fn try_cast<NewT>(self: Self) -> Option<Translation3D<NewT, Src, Dst>>` - Fallible cast from one numeric representation to another, preserving the units.
- `fn to_f32(self: Self) -> Translation3D<f32, Src, Dst>` - Cast into an `f32` vector.
- `fn to_f64(self: Self) -> Translation3D<f64, Src, Dst>` - Cast into an `f64` vector.
- `fn to_usize(self: Self) -> Translation3D<usize, Src, Dst>` - Cast into an `usize` vector, truncating decimals if any.
- `fn to_u32(self: Self) -> Translation3D<u32, Src, Dst>` - Cast into an `u32` vector, truncating decimals if any.
- `fn to_i32(self: Self) -> Translation3D<i32, Src, Dst>` - Cast into an i32 vector, truncating decimals if any.
- `fn to_i64(self: Self) -> Translation3D<i64, Src, Dst>` - Cast into an i64 vector, truncating decimals if any.
- `fn to_vector(self: &Self) -> Vector3D<T, Src>` - Cast into a 3D vector.
- `fn to_array(self: &Self) -> [T; 3]` - Cast into an array with x, y and z.
- `fn to_tuple(self: &Self) -> (T, T, T)` - Cast into a tuple with x, y and z.
- `fn to_untyped(self: &Self) -> Translation3D<T, UnknownUnit, UnknownUnit>` - Drop the units, preserving only the numeric value.
- `fn from_untyped(t: &Translation3D<T, UnknownUnit, UnknownUnit>) -> Self` - Tag a unitless value with units.
- `fn to_transform(self: &Self) -> Transform3D<T, Src, Dst>` - Returns the matrix representation of this translation.
- `fn transform_point3d(self: &Self, p: &Point3D<T, Src>) -> Point3D<<T as >::Output, Dst>` - Translate a point and cast its unit.
- `fn transform_point2d(self: &Self, p: &Point2D<T, Src>) -> Point2D<<T as >::Output, Dst>` - Translate a point and cast its unit.
- `fn transform_box2d(self: &Self, b: &Box2D<T, Src>) -> Box2D<<T as >::Output, Dst>` - Translate a 2D box and cast its unit.
- `fn transform_box3d(self: &Self, b: &Box3D<T, Src>) -> Box3D<<T as >::Output, Dst>` - Translate a 3D box and cast its unit.
- `fn transform_rect(self: &Self, r: &Rect<T, Src>) -> Rect<T, Dst>` - Translate a rectangle and cast its unit.
- `fn inverse(self: &Self) -> Translation3D<<T as >::Output, Dst, Src>` - Return the inverse transformation.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Add**
  - `fn add(self: Self, other: Translation3D<T, Dst1, Dst2>) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(v: Vector3D<T, Src>) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Translation3D<T, Dst, Dst>)`
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: Translation3D<T, Dst, Dst>)`
- **Default**
  - `fn default() -> Self`
- **Sub**
  - `fn sub(self: Self, other: Translation3D<T, Dst1, Dst2>) -> <Self as >::Output`
- **Hash**
  - `fn hash<H>(self: &Self, h: & mut H)`



