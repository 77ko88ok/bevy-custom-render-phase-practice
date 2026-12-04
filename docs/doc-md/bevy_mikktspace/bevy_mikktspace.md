**bevy_mikktspace**

# Module: bevy_mikktspace

## Contents

**Structs**

- [`TangentSpace`](#tangentspace) - Wraps the relevant results generated when calculating the tangent space for

**Enums**

- [`GenerateTangentSpaceError`](#generatetangentspaceerror) - Error returned when failing to generate tangent spaces for a geometry.

**Functions**

- [`generate_tangents`](#generate_tangents) - Generates [`TangentSpace`]s for the provided geometry with the grouping
- [`generate_tangents_with_threshold`](#generate_tangents_with_threshold) - Generates [`TangentSpace`]s for the provided geometry with a provided `threshold`

**Traits**

- [`Geometry`](#geometry) - Provides an interface for reading vertex information from geometry, and writing

---

## bevy_mikktspace::GenerateTangentSpaceError

*Enum*

Error returned when failing to generate tangent spaces for a geometry.

**Traits:** Error

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, _f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_mikktspace::Geometry

*Trait*

Provides an interface for reading vertex information from geometry, and writing
back out the calculated tangent space information.

Without the `std` feature, there is no default implementation for [`Ops`]
provided.
Instead, you must also provide a type implementing [`Ops`] using an alternative
math backend, such as [`libm`].

[`libm`]: https://docs.rs/libm

**Methods:**

- `num_faces`: Returns the number of faces on the mesh to be processed.
- `num_vertices_of_face`: Returns the number of vertices on face number `face`.
- `position`: Returns the position of the referenced `face` of vertex number `vert`.
- `normal`: Returns the normal of the referenced `face` of vertex number `vert`.
- `tex_coord`: Returns the texture coordinate of the referenced `face` of vertex number `vert`.
- `set_tangent`: This function is used to return tangent space results to the application.



## bevy_mikktspace::TangentSpace

*Struct*

Wraps the relevant results generated when calculating the tangent space for
a particular vertex on a particular face.

Typically, you will call [`tangent`](TangentSpace::tangent) to retrieve the
tangent value.

**Methods:**

- `fn tangent(self: &Self) -> [f32; 3]` - Returns the normalized tangent as an `[x, y, z]` array.
- `fn bi_tangent(self: &Self) -> [f32; 3]` - Returns the normalized bi-tangent as an `[x, y, z]` array.
- `fn tangent_magnitude(self: &Self) -> f32` - Returns the magnitude of the tangent.
- `fn bi_tangent_magnitude(self: &Self) -> f32` - Returns the magnitude of the bi-tangent.
- `fn is_orientation_preserving(self: &Self) -> bool` - Indicates if this generated tangent preserves the original orientation of
- `fn tangent_encoded(self: &Self) -> [f32; 4]` - Returns an encoded summary of the tangent and bi-tangent as an `[x, y, z, w]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_mikktspace::generate_tangents

*Function*

Generates [`TangentSpace`]s for the provided geometry with the grouping
threshold disabled.

```rust
fn generate_tangents<I, O>(interface: & mut I) -> Result<(), GenerateTangentSpaceError>
```



## bevy_mikktspace::generate_tangents_with_threshold

*Function*

Generates [`TangentSpace`]s for the provided geometry with a provided `threshold`
for vertex grouping.

Note that unlike the original C implementation, which accepted an _angular_ threshold,
this function accepts a _linear_ threshold.
The angular threshold can be converted into a linear one trivially using cosine.

```ignore
let angular_threshold = 180_f32;
let linear_threshold = angular_threshold.to_radians().cos();
```

Appropriate threshold values should be in the range `[-1..=1]`.

```rust
fn generate_tangents_with_threshold<I, O>(interface: & mut I, threshold: f32) -> Result<(), GenerateTangentSpaceError>
```



