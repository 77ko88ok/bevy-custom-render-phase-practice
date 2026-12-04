**bevy_gizmos > grid**

# Module: grid

## Contents

**Structs**

- [`GridBuilder2d`](#gridbuilder2d) - A builder returned by [`GizmoBuffer::grid`] and [`GizmoBuffer::grid_2d`]
- [`GridBuilder3d`](#gridbuilder3d) - A builder returned by [`GizmoBuffer::grid_3d`]

---

## bevy_gizmos::grid::GridBuilder2d

*Struct*

A builder returned by [`GizmoBuffer::grid`] and [`GizmoBuffer::grid_2d`]

**Generic Parameters:**
- 'a
- Config
- Clear

**Methods:**

- `fn skew_x(self: Self, skew: f32) -> Self` - Skews the grid by `tan(skew)` in the x direction.
- `fn skew_y(self: Self, skew: f32) -> Self` - Skews the grid by `tan(skew)` in the y direction.
- `fn skew(self: Self, skew: Vec2) -> Self` - Skews the grid by `tan(skew)` in the x and y directions.
- `fn outer_edges_x(self: Self) -> Self` - Declare that the outer edges of the grid parallel to the x axis should be drawn.
- `fn outer_edges_y(self: Self) -> Self` - Declare that the outer edges of the grid parallel to the y axis should be drawn.
- `fn outer_edges(self: Self) -> Self` - Declare that all outer edges of the grid should be drawn.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



## bevy_gizmos::grid::GridBuilder3d

*Struct*

A builder returned by [`GizmoBuffer::grid_3d`]

**Generic Parameters:**
- 'a
- Config
- Clear

**Methods:**

- `fn skew_x(self: Self, skew: f32) -> Self` - Skews the grid by `tan(skew)` in the x direction.
- `fn skew_y(self: Self, skew: f32) -> Self` - Skews the grid by `tan(skew)` in the y direction.
- `fn skew_z(self: Self, skew: f32) -> Self` - Skews the grid by `tan(skew)` in the z direction.
- `fn skew(self: Self, skew: Vec3) -> Self` - Skews the grid by `tan(skew)` in the x, y and z directions.
- `fn outer_edges_x(self: Self) -> Self` - Declare that the outer edges of the grid parallel to the x axis should be drawn.
- `fn outer_edges_y(self: Self) -> Self` - Declare that the outer edges of the grid parallel to the y axis should be drawn.
- `fn outer_edges_z(self: Self) -> Self` - Declare that the outer edges of the grid parallel to the z axis should be drawn.
- `fn outer_edges(self: Self) -> Self` - Declare that all outer edges of the grid should be drawn.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)` - Draws a grid, by drawing lines with the stored [`GizmoBuffer`]



