**bevy_gizmos > rounded_box**

# Module: rounded_box

## Contents

**Structs**

- [`RoundedCuboidBuilder`](#roundedcuboidbuilder) - A builder returned by [`GizmoBuffer::rounded_cuboid`]
- [`RoundedRectBuilder`](#roundedrectbuilder) - A builder returned by [`GizmoBuffer::rounded_rect`] and [`GizmoBuffer::rounded_rect_2d`]

---

## bevy_gizmos::rounded_box::RoundedCuboidBuilder

*Struct*

A builder returned by [`GizmoBuffer::rounded_cuboid`]

**Generic Parameters:**
- 'a
- Config
- Clear

**Methods:**

- `fn edge_radius(self: Self, edge_radius: f32) -> Self` - Change the radius of the edges to be `edge_radius`.
- `fn arc_resolution(self: Self, arc_resolution: u32) -> Self` - Change the resolution of the arcs at the edges of the cuboid.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



## bevy_gizmos::rounded_box::RoundedRectBuilder

*Struct*

A builder returned by [`GizmoBuffer::rounded_rect`] and [`GizmoBuffer::rounded_rect_2d`]

**Generic Parameters:**
- 'a
- Config
- Clear

**Methods:**

- `fn corner_radius(self: Self, corner_radius: f32) -> Self` - Change the radius of the corners to be `corner_radius`.
- `fn arc_resolution(self: Self, arc_resolution: u32) -> Self` - Change the resolution of the arcs at the corners of the rectangle.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



