**euclid > transform3d**

# Module: transform3d

## Contents

**Structs**

- [`Transform3D`](#transform3d) - A 3d transform stored as a column-major 4 by 4 matrix.

---

## euclid::transform3d::Transform3D

*Struct*

A 3d transform stored as a column-major 4 by 4 matrix.

Transforms can be parametrized over the source and destination units, to describe a
transformation from a space to another.
For example, `Transform3D<f32, WorldSpace, ScreenSpace>::transform_point3d`
takes a `Point3D<f32, WorldSpace>` and returns a `Point3D<f32, ScreenSpace>`.

Transforms expose a set of convenience methods for pre- and post-transformations.
Pre-transformations (`pre_*` methods) correspond to adding an operation that is
applied before the rest of the transformation, while post-transformations (`then_*`
methods) add an operation that is applied after.

When translating `Transform3D` into general matrix representations, consider that the
representation follows the column major notation with column vectors.

```text
 |x'|   | m11 m12 m13 m14 |   |x|
 |y'|   | m21 m22 m23 m24 |   |y|
 |z'| = | m31 m32 m33 m34 | x |z|
 |w |   | m41 m42 m43 m44 |   |1|
```

The translation terms are `m41`, `m42` and `m43`.

**Generic Parameters:**
- T
- Src
- Dst

**Fields:**
- `m11: T`
- `m12: T`
- `m13: T`
- `m14: T`
- `m21: T`
- `m22: T`
- `m23: T`
- `m24: T`
- `m31: T`
- `m32: T`
- `m33: T`
- `m34: T`
- `m41: T`
- `m42: T`
- `m43: T`
- `m44: T`

**Methods:**

- `fn ortho(left: T, right: T, bottom: T, top: T, near: T, far: T) -> Self` - Create an orthogonal projection transform.
- `fn is_backface_visible(self: &Self) -> bool` - Check whether shapes on the XY plane with Z pointing towards the
- `fn is_invertible(self: &Self) -> bool` - Returns whether it is possible to compute the inverse transform.
- `fn inverse(self: &Self) -> Option<Transform3D<T, Dst, Src>>` - Returns the inverse transform if possible.
- `fn determinant(self: &Self) -> T` - Compute the determinant of the transform.
- `fn mul_s(self: &Self, x: T) -> Self` - Multiplies all of the transform's component by a scalar and returns the result.
- `fn from_scale(scale: Scale<T, Src, Dst>) -> Self` - Convenience function to create a scale transform from a `Scale`.
- `fn transform_point2d_homogeneous(self: &Self, p: Point2D<T, Src>) -> HomogeneousVector<T, Dst>` - Returns the homogeneous vector corresponding to the transformed 2d point.
- `fn transform_point2d(self: &Self, p: Point2D<T, Src>) -> Option<Point2D<T, Dst>>` - Returns the given 2d point transformed by this transform, if the transform makes sense,
- `fn transform_vector2d(self: &Self, v: Vector2D<T, Src>) -> Vector2D<T, Dst>` - Returns the given 2d vector transformed by this matrix.
- `fn transform_point3d_homogeneous(self: &Self, p: Point3D<T, Src>) -> HomogeneousVector<T, Dst>` - Returns the homogeneous vector corresponding to the transformed 3d point.
- `fn transform_point3d(self: &Self, p: Point3D<T, Src>) -> Option<Point3D<T, Dst>>` - Returns the given 3d point transformed by this transform, if the transform makes sense,
- `fn transform_vector3d(self: &Self, v: Vector3D<T, Src>) -> Vector3D<T, Dst>` - Returns the given 3d vector transformed by this matrix.
- `fn outer_transformed_rect(self: &Self, rect: &Rect<T, Src>) -> Option<Rect<T, Dst>>` - Returns a rectangle that encompasses the result of transforming the given rectangle by this
- `fn outer_transformed_box2d(self: &Self, b: &Box2D<T, Src>) -> Option<Box2D<T, Dst>>` - Returns a 2d box that encompasses the result of transforming the given box by this
- `fn outer_transformed_box3d(self: &Self, b: &Box3D<T, Src>) -> Option<Box3D<T, Dst>>` - Returns a 3d box that encompasses the result of transforming the given box by this
- `fn scale(x: T, y: T, z: T) -> Self` - Create a 3d scale transform:
- `fn pre_scale(self: &Self, x: T, y: T, z: T) -> Self` - Returns a transform with a scale applied before self's transformation.
- `fn then_scale(self: &Self, x: T, y: T, z: T) -> Self` - Returns a transform with a scale applied after self's transformation.
- `fn new(m11: T, m12: T, m13: T, m14: T, m21: T, m22: T, m23: T, m24: T, m31: T, m32: T, m33: T, m34: T, m41: T, m42: T, m43: T, m44: T) -> Self` - Create a transform specifying all of it's component as a 4 by 4 matrix.
- `fn new_2d(m11: T, m12: T, m21: T, m22: T, m41: T, m42: T) -> Self` - Create a transform representing a 2d transformation from the components
- `fn is_2d(self: &Self) -> bool` - Returns `true` if this transform can be represented with a `Transform2D`.
- `fn then<NewDst>(self: &Self, other: &Transform3D<T, Dst, NewDst>) -> Transform3D<T, Src, NewDst>` - Returns the multiplication of the two matrices such that mat's transformation
- `fn to_array(self: &Self) -> [T; 16]` - Returns an array containing this transform's terms.
- `fn to_array_transposed(self: &Self) -> [T; 16]` - Returns an array containing this transform's terms transposed.
- `fn to_arrays(self: &Self) -> [[T; 4]; 4]` - Equivalent to `to_array` with elements packed four at a time
- `fn to_arrays_transposed(self: &Self) -> [[T; 4]; 4]` - Equivalent to `to_array_transposed` with elements packed
- `fn from_array(array: [T; 16]) -> Self` - Create a transform providing its components via an array
- `fn from_arrays(array: [[T; 4]; 4]) -> Self` - Equivalent to `from_array` with elements packed four at a time
- `fn from_untyped(m: &Transform3D<T, UnknownUnit, UnknownUnit>) -> Self` - Tag a unitless value with units.
- `fn to_untyped(self: &Self) -> Transform3D<T, UnknownUnit, UnknownUnit>` - Drop the units, preserving only the numeric value.
- `fn with_source<NewSrc>(self: &Self) -> Transform3D<T, NewSrc, Dst>` - Returns the same transform with a different source unit.
- `fn with_destination<NewDst>(self: &Self) -> Transform3D<T, Src, NewDst>` - Returns the same transform with a different destination unit.
- `fn to_2d(self: &Self) -> Transform2D<T, Src, Dst>` - Create a 2D transform picking the relevant terms from this transform.
- `fn is_scale_offset_2d_eps(self: &Self, epsilon: T) -> bool` - Returns true if self can be represented as a 2d scale+offset
- `fn to_scale_offset2d(self: &Self) -> Option<ScaleOffset2D<T, Src, Dst>>` - Creates a 2D scale+offset transform from the current transform.
- `fn identity() -> Self` - Creates an identity matrix:
- `fn perspective(d: T) -> Self` - Create a simple perspective transform, projecting to the plane `z = -d`.
- `fn project_to_2d(self: &Self) -> Self` - Returns a projection of this transform in 2d space.
- `fn cast<NewT>(self: &Self) -> Transform3D<NewT, Src, Dst>` - Cast from one numeric representation to another, preserving the units.
- `fn try_cast<NewT>(self: &Self) -> Option<Transform3D<NewT, Src, Dst>>` - Fallible cast from one numeric representation to another, preserving the units.
- `fn translation(x: T, y: T, z: T) -> Self` - Create a 3d translation transform:
- `fn pre_translate(self: &Self, v: Vector3D<T, Src>) -> Self` - Returns a transform with a translation applied before self's transformation.
- `fn then_translate(self: &Self, v: Vector3D<T, Dst>) -> Self` - Returns a transform with a translation applied after self's transformation.

**Traits:** Copy, Eq

**Trait Implementations:**

- **From**
  - `fn from(t: Translation3D<T, Src, Dst>) -> Self`
- **Default**
  - `fn default() -> Self` - Returns the [identity transform](Self::identity).
- **From**
  - `fn from(t: Transform2D<T, Src, Dst>) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, h: & mut H)`
- **From**
  - `fn from(s: Scale<T, Src, Dst>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



