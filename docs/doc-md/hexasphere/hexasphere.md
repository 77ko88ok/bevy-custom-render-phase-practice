**hexasphere**

# Module: hexasphere

## Contents

**Modules**

- [`interpolation`](#interpolation)
- [`shapes`](#shapes)

**Structs**

- [`Subdivided`](#subdivided)
- [`Triangle`](#triangle)

**Traits**

- [`BaseShape`](#baseshape)

---

## hexasphere::BaseShape

*Trait*


Defines the geometry of the shape to be subdivided, and the functions
used in interpolation.

If you want to use a different interpolation function,
implement this trait for a new type, and carry over only
the properties you'd like to keep:

```rust
# use hexasphere::BaseShape;
use hexasphere::{Triangle, shapes::IcoSphereBase};
use glam::Vec3A;
// Uses linear interpolation instead of spherical.
struct FlatIcosahedron;

impl BaseShape for FlatIcosahedron {
    // Keep the initial parameters.
    fn initial_points(&self) -> Vec<Vec3A> {
        IcoSphereBase.initial_points()
    }

    fn triangles(&self) -> Box<[Triangle]> {
        IcoSphereBase.triangles()
    }
    const EDGES: usize = IcoSphereBase::EDGES;

    // Swap out what you'd like to change.
    fn interpolate(&self, a: Vec3A, b: Vec3A, p: f32) -> Vec3A {
        hexasphere::interpolation::lerp(a, b, p)
    }

    fn interpolate_half(&self, a: Vec3A, b: Vec3A) -> Vec3A {
        hexasphere::interpolation::lerp_half(a, b)
    }

    fn interpolate_multiple(&self, a: Vec3A, b: Vec3A, indices: &[u32], points: &mut [Vec3A]) {
        hexasphere::interpolation::lerp_multiple(a, b, indices, points);
    }
}
```

Or, create your own shape, by changing the values for
[`initial_points`], [`triangles`], and [`EDGES`]. Check
the documentation for these members individually on how
they should be implemented.

[`initial_points`]: #tymethod.initial_points
[`triangles`]: #tymethod.triangles
[`EDGES`]: #associatedconstant.EDGES


**Methods:**

- `initial_points`: 
- `triangles`: 
- `EDGES`: 
- `interpolate`: 
- `interpolate_half`: 
- `interpolate_multiple`: 



## hexasphere::Subdivided

*Struct*


A subdivided shape generated from some [`BaseShape`] and a subdivision level.

The subdivided shape is defined, as is conventional in most 3D graphics systems,
as a list of vertices, and a list of indices into the vertex list which connect
the vertices into primitive shapes. [`Subdivided`] can provide triangle-list indices
indices for solid surface rendering, and line-strip indices for wireframe rendering.

All main triangles specified by `S` in [`BaseShape`]
are expected to be in counter clockwise winding.

Points are preferably stored with coordinates less
than or equal to `1.0`. This is why all default shapes
lie on the unit sphere.


**Generic Parameters:**
- T
- S

**Methods:**

- `fn radius_shapes(self: &Self) -> f32`
- `fn new<impl FnMut(Vec3A) -> T>(subdivisions: usize, generator: impl Trait) -> Self` - Creates the base shape from `S` and subdivides it.
- `fn new_custom_shape<impl FnMut(Vec3A) -> T>(subdivisions: usize, generator: impl Trait, shape: S) -> Self`
- `fn subdivide(self: & mut Self, amount: usize)`
- `fn calculate_values<impl FnMut(Vec3A) -> T>(self: & mut Self, generator: impl Trait)`
- `fn raw_points(self: &Self) -> &[Vec3A]`
- `fn get_indices(self: &Self, triangle: usize, buffer: & mut Vec<u32>)`
- `fn get_all_indices(self: &Self) -> Vec<u32>`
- `fn get_line_indices<impl FnMut(&mut Vec<u32>)>(self: &Self, buffer: & mut Vec<u32>, triangle: usize, delta: usize, breaks: impl Trait)`
- `fn get_major_edge_line_indices(self: &Self, edge: usize, buffer: & mut Vec<u32>, delta: usize)`
- `fn get_major_edges_line_indices<impl FnMut(&mut Vec<u32>)>(self: &Self, buffer: & mut Vec<u32>, delta: u32, breaks: impl Trait)`
- `fn get_all_line_indices<impl FnMut(&mut Vec<u32>)>(self: &Self, delta: usize, breaks: impl Trait) -> Vec<u32>`
- `fn subdivisions(self: &Self) -> usize`
- `fn raw_data(self: &Self) -> &[T]`
- `fn raw_data_mut(self: & mut Self) -> & mut [T]`
- `fn indices_per_main_triangle(self: &Self) -> usize`
- `fn vertices_per_main_triangle_shared(self: &Self) -> usize`
- `fn vertices_per_main_triangle_unique(self: &Self) -> usize`
- `fn shared_vertices(self: &Self) -> usize`
- `fn linear_distance(self: &Self, p1: u32, p2: u32, radius: f32) -> f32`
- `fn main_triangles(self: &Self) -> &[Triangle]`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## hexasphere::Triangle

*Struct*


A main triangle on the base shape of a subdivided shape.

Main triangles are those which are part of the definition of the base shape,
rather than created by subdivision.

The specification of the library expects `a`, `b`, and `c`
to be in a counter-clockwise winding.


**Fields:**
- `a: u32`
- `b: u32`
- `c: u32`
- `ab_edge: usize`
- `bc_edge: usize`
- `ca_edge: usize`

**Methods:**

- `fn new(a: u32, b: u32, c: u32, ab_edge: usize, bc_edge: usize, ca_edge: usize) -> Self`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## Module: interpolation



## Module: shapes



