**euclid > transform2d**

# Module: transform2d

## Contents

**Structs**

- [`ScaleOffset2D`](#scaleoffset2d)
- [`Transform2D`](#transform2d) - A 2d transform represented by a column-major 3 by 3 matrix, compressed down to 3 by 2.

---

## euclid::transform2d::ScaleOffset2D

*Struct*

**Generic Parameters:**
- T
- Src
- Dst

**Fields:**
- `sx: T`
- `sy: T`
- `tx: T`
- `ty: T`

**Methods:**

- `fn identity() -> Self` - Create an identity transform.
- `fn new(sx: T, sy: T, tx: T, ty: T) -> Self` - Create a transform with provided scale and offset terms.
- `fn scale(sx: T, sy: T) -> Self` - Create a transform from a scale.
- `fn offset(tx: T, ty: T) -> Self` - Create a transform from an offset.
- `fn transform_point(self: &Self, p: Point2D<T, Src>) -> Point2D<T, Dst>` - Returns the given point transformed by this transform.
- `fn transform_vector(self: &Self, v: Vector2D<T, Src>) -> Vector2D<T, Dst>` - Returns the given vector transformed by this transform.
- `fn transform_box(self: &Self, b: &Box2D<T, Src>) -> Box2D<T, Dst>` - Returns the given box transformed by this transform.
- `fn transform_rect(self: &Self, r: &Rect<T, Src>) -> Rect<T, Dst>` - Returns the given rectangle transformed by this transform.
- `fn then<NewDst>(self: &Self, other: &ScaleOffset2D<T, Dst, NewDst>) -> ScaleOffset2D<T, Src, NewDst>` - Produce a ScaleOffset2D that includes both self and other.
- `fn pre_translate(self: &Self, v: Vector2D<T, Src>) -> Self` - Applies a translation before self's transformation and returns the resulting transform.
- `fn then_translate(self: &Self, v: Vector2D<T, Dst>) -> Self` - Applies a translation after self's transformation and returns the resulting transform.
- `fn pre_scale(self: &Self, sx: T, sy: T) -> Self` - Applies a scale before self's transformation and returns the resulting transform.
- `fn then_scale(self: &Self, sx: T, sy: T) -> Self` - Applies a scale after self's transformation and returns the resulting transform.
- `fn is_invertible(self: &Self) -> bool` - Returns whether it is possible to compute the inverse transform.
- `fn inverse(self: &Self) -> Option<ScaleOffset2D<T, Dst, Src>>` - Returns the inverse transform if possible.
- `fn to_transform2d(self: &Self) -> Transform2D<T, Src, Dst>` - Returns the same transform using Transform2D's matrix representation.
- `fn to_transform3d(self: &Self) -> Transform3D<T, Src, Dst>` - Returns the same transform using Transform3D's matrix representation.
- `fn to_array(self: &Self) -> [T; 4]` - Returns an array containing this transform's terms.
- `fn with_source<NewSrc>(self: &Self) -> ScaleOffset2D<T, NewSrc, Dst>` - Returns the same transform with a different source unit.
- `fn with_destination<NewDst>(self: &Self) -> ScaleOffset2D<T, Src, NewDst>` - Returns the same transform with a different destination unit.
- `fn to_untyped(self: &Self) -> ScaleOffset2D<T, UnknownUnit, UnknownUnit>` - Drop the units, preserving only the numeric value.
- `fn from_untyped(val: ScaleOffset2D<T, UnknownUnit, UnknownUnit>) -> Self` - Tag a unitless value with units.

**Traits:** Copy, Eq

**Trait Implementations:**

- **From**
  - `fn from(t: Translation2D<T, Src, Dst>) -> Self`
- **From**
  - `fn from(s: Scale<T, Src, Dst>) -> Self`
- **Default**
  - `fn default() -> Self` - Returns the [identity transform](ScaleOffset2D::identity).
- **Hash**
  - `fn hash<H>(self: &Self, h: & mut H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## euclid::transform2d::Transform2D

*Struct*

A 2d transform represented by a column-major 3 by 3 matrix, compressed down to 3 by 2.

Transforms can be parametrized over the source and destination units, to describe a
transformation from a space to another.
For example, `Transform2D<f32, WorldSpace, ScreenSpace>::transform_point4d`
takes a `Point2D<f32, WorldSpace>` and returns a `Point2D<f32, ScreenSpace>`.

Transforms expose a set of convenience methods for pre- and post-transformations.
Pre-transformations (`pre_*` methods) correspond to adding an operation that is
applied before the rest of the transformation, while post-transformations (`then_*`
methods) add an operation that is applied after.

The matrix representation is conceptually equivalent to a 3 by 3 matrix transformation
compressed to 3 by 2 with the components that aren't needed to describe the set of 2d
transformations we are interested in implicitly defined:

```text
 | m11 m21 m31 |   |x|   |x'|
 | m12 m22 m32 | x |y| = |y'|
 |   0   0   1 |   |1|   |1 |
```

When translating `Transform2D` into general matrix representations, consider that the
representation follows the column-major notation with column vectors.

The translation terms are `m31` and `m32`.

**Generic Parameters:**
- T
- Src
- Dst

**Fields:**
- `m11: T`
- `m12: T`
- `m21: T`
- `m22: T`
- `m31: T`
- `m32: T`

**Methods:**

- `fn transform_point(self: &Self, point: Point2D<T, Src>) -> Point2D<T, Dst>` - Returns the given point transformed by this transform.
- `fn transform_vector(self: &Self, vec: Vector2D<T, Src>) -> Vector2D<T, Dst>` - Returns the given vector transformed by this matrix.
- `fn outer_transformed_rect(self: &Self, rect: &Rect<T, Src>) -> Rect<T, Dst>` - Returns a rectangle that encompasses the result of transforming the given rectangle by this
- `fn outer_transformed_box(self: &Self, b: &Box2D<T, Src>) -> Box2D<T, Dst>` - Returns a box that encompasses the result of transforming the given box by this
- `fn scale(x: T, y: T) -> Self` - Create a 2d scale transform:
- `fn then_scale(self: &Self, x: T, y: T) -> Self` - Applies a scale after self's transformation and returns the resulting transform.
- `fn pre_scale(self: &Self, x: T, y: T) -> Self` - Applies a scale before self's transformation and returns the resulting transform.
- `fn then<NewDst>(self: &Self, mat: &Transform2D<T, Dst, NewDst>) -> Transform2D<T, Src, NewDst>` - Returns the multiplication of the two matrices such that mat's transformation
- `fn identity() -> Self` - Create an identity matrix:
- `fn determinant(self: &Self) -> T` - Computes and returns the determinant of this transform.
- `fn is_invertible(self: &Self) -> bool` - Returns whether it is possible to compute the inverse transform.
- `fn inverse(self: &Self) -> Option<Transform2D<T, Dst, Src>>` - Returns the inverse transform if possible.
- `fn to_array(self: &Self) -> [T; 6]` - Returns an array containing this transform's terms.
- `fn to_array_transposed(self: &Self) -> [T; 6]` - Returns an array containing this transform's terms transposed.
- `fn to_arrays(self: &Self) -> [[T; 2]; 3]` - Equivalent to `to_array` with elements packed two at a time
- `fn from_array(array: [T; 6]) -> Self` - Create a transform providing its components via an array
- `fn from_arrays(array: [[T; 2]; 3]) -> Self` - Equivalent to `from_array` with elements packed two at a time
- `fn to_untyped(self: &Self) -> Transform2D<T, UnknownUnit, UnknownUnit>` - Drop the units, preserving only the numeric value.
- `fn from_untyped(p: &Transform2D<T, UnknownUnit, UnknownUnit>) -> Self` - Tag a unitless value with units.
- `fn with_source<NewSrc>(self: &Self) -> Transform2D<T, NewSrc, Dst>` - Returns the same transform with a different source unit.
- `fn with_destination<NewDst>(self: &Self) -> Transform2D<T, Src, NewDst>` - Returns the same transform with a different destination unit.
- `fn to_3d(self: &Self) -> Transform3D<T, Src, Dst>` - Create a 3D transform from the current transform
- `fn is_scale_offset_eps(self: &Self, epsilon: T) -> bool` - Returns true if self can be represented as a 2d scale+offset
- `fn to_scale_offset(self: &Self) -> ScaleOffset2D<T, Src, Dst>` - Creates a 2D scale+offset transform from the current transform.
- `fn translation(x: T, y: T) -> Self` - Create a 2d translation transform:
- `fn then_translate(self: &Self, v: Vector2D<T, Dst>) -> Self` - Applies a translation after self's transformation and returns the resulting transform.
- `fn pre_translate(self: &Self, v: Vector2D<T, Src>) -> Self` - Applies a translation before self's transformation and returns the resulting transform.
- `fn cast<NewT>(self: &Self) -> Transform2D<NewT, Src, Dst>` - Cast from one numeric representation to another, preserving the units.
- `fn try_cast<NewT>(self: &Self) -> Option<Transform2D<NewT, Src, Dst>>` - Fallible cast from one numeric representation to another, preserving the units.
- `fn new(m11: T, m12: T, m21: T, m22: T, m31: T, m32: T) -> Self` - Create a transform specifying its components in using the column-major-column-vector

**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self` - Returns the [identity transform](Transform2D::identity).
- **From**
  - `fn from(s: Scale<T, Src, Dst>) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, h: & mut H)`
- **From**
  - `fn from(t: Translation2D<T, Src, Dst>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(t: ScaleOffset2D<T, Src, Dst>) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



