**euclid > homogen**

# Module: homogen

## Contents

**Structs**

- [`HomogeneousVector`](#homogeneousvector) - Homogeneous vector in 3D space.

---

## euclid::homogen::HomogeneousVector

*Struct*

Homogeneous vector in 3D space.

**Generic Parameters:**
- T
- U

**Fields:**
- `x: T`
- `y: T`
- `z: T`
- `w: T`

**Methods:**

- `fn new(x: T, y: T, z: T, w: T) -> Self` - Constructor taking scalar values directly.
- `fn to_point2d(self: Self) -> Option<Point2D<T, U>>` - Convert into Cartesian 2D point.
- `fn to_point3d(self: Self) -> Option<Point3D<T, U>>` - Convert into Cartesian 3D point.

**Traits:** Eq, Copy

**Trait Implementations:**

- **From**
  - `fn from(v: Vector3D<T, U>) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **From**
  - `fn from(v: Vector2D<T, U>) -> Self`
- **From**
  - `fn from(p: Point3D<T, U>) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, h: & mut H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(p: Point2D<T, U>) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



