**hexasphere > shapes**

# Module: shapes

## Contents

**Structs**

- [`CubeBase`](#cubebase)
- [`IcoSphereBase`](#icospherebase)
- [`NormIcoSphereBase`](#normicospherebase)
- [`SquareBase`](#squarebase)
- [`TetraSphereBase`](#tetraspherebase)
- [`TriangleBase`](#trianglebase)

**Type Aliases**

- [`CubeSphere`](#cubesphere)
- [`IcoSphere`](#icosphere)
- [`NormIcoSphere`](#normicosphere)
- [`SquarePlane`](#squareplane)
- [`TetraSphere`](#tetrasphere)
- [`TrianglePlane`](#triangleplane)

---

## hexasphere::shapes::CubeBase

*Struct*


Implements a cube as the base shape.

- 8 vertices
- 12 faces (2 triangles per face makes 12 technically)
- 18 edges

This is a cube where half the diagonal is 1.0. This is to
enable this to be used in making a sphere.


**Unit Struct**

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **BaseShape**
  - `fn initial_points(self: &Self) -> Vec<Vec3A>`
  - `fn triangles(self: &Self) -> Box<[Triangle]>`
  - `fn interpolate(self: &Self, a: Vec3A, b: Vec3A, p: f32) -> Vec3A`
  - `fn interpolate_half(self: &Self, a: Vec3A, b: Vec3A) -> Vec3A`
  - `fn interpolate_multiple(self: &Self, a: Vec3A, b: Vec3A, indices: &[u32], points: & mut [Vec3A])`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## hexasphere::shapes::CubeSphere

*Type Alias*: `super::Subdivided<T, CubeBase>`


A cube sphere.

See [`CubeBase`].




## hexasphere::shapes::IcoSphere

*Type Alias*: `super::Subdivided<T, IcoSphereBase>`


Icosphere.

See [`IcoSphereBase`].




## hexasphere::shapes::IcoSphereBase

*Struct*


Implements an icosahedron as the base shape.

- 12 vertices
- 20 faces
- 30 edges

This shape has the best results for a sphere.

The resulting smaller triangles are close to being
equilateral, so if one draws lines from the center
of the each triangle to the middle of the each edge
then the result will be 12 pentagons and many hexagons.


**Unit Struct**

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **BaseShape**
  - `fn initial_points(self: &Self) -> Vec<Vec3A>`
  - `fn triangles(self: &Self) -> Box<[Triangle]>`
  - `fn interpolate(self: &Self, a: Vec3A, b: Vec3A, p: f32) -> Vec3A`
  - `fn interpolate_half(self: &Self, a: Vec3A, b: Vec3A) -> Vec3A`
  - `fn interpolate_multiple(self: &Self, a: Vec3A, b: Vec3A, indices: &[u32], points: & mut [Vec3A])`



## hexasphere::shapes::NormIcoSphere

*Type Alias*: `super::Subdivided<T, NormIcoSphereBase>`


Normalized Icosphere.

See [`NormIcoSphereBase`].




## hexasphere::shapes::NormIcoSphereBase

*Struct*


Implements the same shape as [`IcoSphereBase`], however
it uses normalized linear interpolation, rather than
geometric spherical linear interpolation. (`nlerp` over `slerp`).


**Unit Struct**

**Traits:** Copy

**Trait Implementations:**

- **BaseShape**
  - `fn initial_points(self: &Self) -> Vec<Vec3A>`
  - `fn triangles(self: &Self) -> Box<[Triangle]>`
  - `fn interpolate(self: &Self, a: Vec3A, b: Vec3A, p: f32) -> Vec3A`
  - `fn interpolate_half(self: &Self, a: Vec3A, b: Vec3A) -> Vec3A`
  - `fn interpolate_multiple(self: &Self, a: Vec3A, b: Vec3A, indices: &[u32], points: & mut [Vec3A])`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## hexasphere::shapes::SquareBase

*Struct*


Implements a square as the base shape.

- 4 vertices
- 2 faces
- 5 edges

This is a square on the XZ plane.


**Unit Struct**

**Traits:** Copy

**Trait Implementations:**

- **BaseShape**
  - `fn initial_points(self: &Self) -> Vec<Vec3A>`
  - `fn triangles(self: &Self) -> Box<[Triangle]>`
  - `fn interpolate(self: &Self, a: Vec3A, b: Vec3A, p: f32) -> Vec3A`
  - `fn interpolate_half(self: &Self, a: Vec3A, b: Vec3A) -> Vec3A`
  - `fn interpolate_multiple(self: &Self, a: Vec3A, b: Vec3A, indices: &[u32], points: & mut [Vec3A])`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## hexasphere::shapes::SquarePlane

*Type Alias*: `super::Subdivided<T, SquareBase>`


A square.

See [`SquareBase`].




## hexasphere::shapes::TetraSphere

*Type Alias*: `super::Subdivided<T, TetraSphereBase>`


Tetrasphere (Sphere from tetrahedron).

See [`TetraSphereBase`].




## hexasphere::shapes::TetraSphereBase

*Struct*


Implements a tetrahedron as the base shape.

- 4 vertices
- 4 faces
- 6 edges

This shape provides somewhat skewed results for a
sphere, especially at lower subdivisions.
I recommend that subdivisions of higher than 10
be used for acceptable results.


**Unit Struct**

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **BaseShape**
  - `fn initial_points(self: &Self) -> Vec<Vec3A>`
  - `fn triangles(self: &Self) -> Box<[Triangle]>`
  - `fn interpolate(self: &Self, a: Vec3A, b: Vec3A, p: f32) -> Vec3A`
  - `fn interpolate_half(self: &Self, a: Vec3A, b: Vec3A) -> Vec3A`
  - `fn interpolate_multiple(self: &Self, a: Vec3A, b: Vec3A, indices: &[u32], points: & mut [Vec3A])`



## hexasphere::shapes::TriangleBase

*Struct*


Implements a single triangle as the base shape.

- 3 vertices
- 1 face
- 3 edges

This is a triangle on the XZ plane. The circumscribed
circle on the triangle has radius 1.0.


**Unit Struct**

**Traits:** Copy

**Trait Implementations:**

- **BaseShape**
  - `fn initial_points(self: &Self) -> Vec<Vec3A>`
  - `fn triangles(self: &Self) -> Box<[Triangle]>`
  - `fn interpolate(self: &Self, a: Vec3A, b: Vec3A, p: f32) -> Vec3A`
  - `fn interpolate_half(self: &Self, a: Vec3A, b: Vec3A) -> Vec3A`
  - `fn interpolate_multiple(self: &Self, a: Vec3A, b: Vec3A, indices: &[u32], points: & mut [Vec3A])`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## hexasphere::shapes::TrianglePlane

*Type Alias*: `super::Subdivided<T, TriangleBase>`


A triangle.

See [`TriangleBase`].




