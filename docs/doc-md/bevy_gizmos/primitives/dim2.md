**bevy_gizmos > primitives > dim2**

# Module: primitives::dim2

## Contents

**Structs**

- [`Annulus2dBuilder`](#annulus2dbuilder) - Builder for configuring the drawing options of [`Annulus`].
- [`Line2dBuilder`](#line2dbuilder) - Builder for configuring the drawing options of [`Line2d`].
- [`Segment2dBuilder`](#segment2dbuilder) - Builder for configuring the drawing options of [`Segment2d`].

**Traits**

- [`GizmoPrimitive2d`](#gizmoprimitive2d) - A trait for rendering 2D geometric primitives (`P`) with [`GizmoBuffer`].

---

## bevy_gizmos::primitives::dim2::Annulus2dBuilder

*Struct*

Builder for configuring the drawing options of [`Annulus`].

**Generic Parameters:**
- 'a
- Config
- Clear

**Methods:**

- `fn resolution(self: Self, resolution: u32) -> Self` - Set the number of line-segments for each circle of the annulus.
- `fn outer_resolution(self: Self, resolution: u32) -> Self` - Set the number of line-segments for the outer circle of the annulus.
- `fn inner_resolution(self: Self, resolution: u32) -> Self` - Set the number of line-segments for the inner circle of the annulus.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



## bevy_gizmos::primitives::dim2::GizmoPrimitive2d

*Trait*

A trait for rendering 2D geometric primitives (`P`) with [`GizmoBuffer`].

**Methods:**

- `Output`: The output of `primitive_2d`. This is a builder to set non-default values.
- `primitive_2d`: Renders a 2D primitive with its associated details.



## bevy_gizmos::primitives::dim2::Line2dBuilder

*Struct*

Builder for configuring the drawing options of [`Line2d`].

**Generic Parameters:**
- 'a
- Config
- Clear

**Methods:**

- `fn draw_arrow(self: Self, is_enabled: bool) -> Self` - Set the drawing mode of the line (arrow vs. plain line)

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



## bevy_gizmos::primitives::dim2::Segment2dBuilder

*Struct*

Builder for configuring the drawing options of [`Segment2d`].

**Generic Parameters:**
- 'a
- Config
- Clear

**Methods:**

- `fn draw_arrow(self: Self, is_enabled: bool) -> Self` - Set the drawing mode of the line (arrow vs. plain line)

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



