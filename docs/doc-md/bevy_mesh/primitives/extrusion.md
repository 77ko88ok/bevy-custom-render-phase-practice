**bevy_mesh > primitives > extrusion**

# Module: primitives::extrusion

## Contents

**Structs**

- [`ExtrusionBuilder`](#extrusionbuilder) - A builder used for creating a [`Mesh`] with an [`Extrusion`] shape.

**Enums**

- [`PerimeterSegment`](#perimetersegment) - A type representing a segment of the perimeter of an extrudable mesh.

**Traits**

- [`Extrudable`](#extrudable) - A trait required for implementing `Meshable` for `Extrusion<T>`.

---

## bevy_mesh::primitives::extrusion::Extrudable

*Trait*

A trait required for implementing `Meshable` for `Extrusion<T>`.

## Warning

By implementing this trait you guarantee that the `primitive_topology` of the mesh returned by
this builder is [`PrimitiveTopology::TriangleList`]
and that your mesh has a [`Mesh::ATTRIBUTE_POSITION`] attribute.

**Methods:**

- `perimeter`: A list of the indices each representing a part of the perimeter of the mesh.



## bevy_mesh::primitives::extrusion::ExtrusionBuilder

*Struct*

A builder used for creating a [`Mesh`] with an [`Extrusion`] shape.

**Generic Parameters:**
- P

**Fields:**
- `base_builder: <P as >::Output`
- `half_depth: f32`
- `segments: usize`

**Methods:**

- `fn resolution(self: Self, resolution: u32) -> Self` - Sets the number of vertices used for the ellipse mesh at each end of the extrusion.
- `fn new(base_shape: &P, depth: f32) -> Self` - Create a new `ExtrusionBuilder<P>` from a given `base_shape` and the full `depth` of the extrusion.
- `fn segments(self: Self, segments: usize) -> Self` - Sets the number of segments along the depth of the extrusion.
- `fn with_inner<impl Fn(P::Output) -> P::Output>(self: Self, func: impl Trait) -> Self` - Apply a function to the inner builder
- `fn resolution(self: Self, resolution: u32) -> Self` - Sets the number of vertices used in constructing the concentric circles of the annulus mesh at each end of the extrusion.
- `fn resolution(self: Self, resolution: u32) -> Self` - Sets the number of vertices used for the circle mesh at each end of the extrusion.
- `fn resolution(self: Self, resolution: u32) -> Self` - Sets the number of vertices used for each hemicircle at the ends of the extrusion.

**Trait Implementations:**

- **MeshBuilder**
  - `fn build(self: &Self) -> Mesh`



## bevy_mesh::primitives::extrusion::PerimeterSegment

*Enum*

A type representing a segment of the perimeter of an extrudable mesh.

**Variants:**
- `Smooth{ first_normal: bevy_math::Vec2, last_normal: bevy_math::Vec2, indices: Vec<u32> }` - This segment of the perimeter will be shaded smooth.
- `Flat{ indices: Vec<u32> }` - This segment of the perimeter will be shaded flat.



