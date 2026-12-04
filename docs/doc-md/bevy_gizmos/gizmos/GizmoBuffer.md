**bevy_gizmos > gizmos > GizmoBuffer**

# Module: gizmos::GizmoBuffer

## Contents

**Functions**

- [`arc_2d`](#arc_2d) - Draw an arc, which is a part of the circumference of a circle, in 2D.
- [`arrow`](#arrow) - Draw an arrow in 3D, from `start` to `end`. Has four tips for convenient viewing from any direction.
- [`arrow_2d`](#arrow_2d) - Draw an arrow in 2D (on the xy plane), from `start` to `end`.
- [`circle`](#circle) - Draw a circle in 3D with the given `isometry` applied.
- [`circle_2d`](#circle_2d) - Draw a circle in 2D with the given `isometry` applied.
- [`cross`](#cross) - Draw a cross in 3D with the given `isometry` applied.
- [`cross_2d`](#cross_2d) - Draw a cross in 2D with the given `isometry` applied.
- [`curve_2d`](#curve_2d) - Draw a curve, at the given time points, sampling in 2D.
- [`curve_3d`](#curve_3d) - Draw a curve, at the given time points, sampling in 3D.
- [`ellipse`](#ellipse) - Draw an ellipse in 3D with the given `isometry` applied.
- [`ellipse_2d`](#ellipse_2d) - Draw an ellipse in 2D with the given `isometry` applied.
- [`grid`](#grid) - Draw a 2D grid in 3D.
- [`grid_2d`](#grid_2d) - Draw a grid in 2D.
- [`grid_3d`](#grid_3d) - Draw a 3D grid of voxel-like cells.
- [`rounded_cuboid`](#rounded_cuboid) - Draw a wireframe cuboid with rounded corners in 3D.
- [`rounded_rect`](#rounded_rect) - Draw a wireframe rectangle with rounded corners in 3D.
- [`rounded_rect_2d`](#rounded_rect_2d) - Draw a wireframe rectangle with rounded corners in 2D.
- [`sphere`](#sphere) - Draw a wireframe sphere in 3D made out of 3 circles around the axes with the given

---

## bevy_gizmos::gizmos::GizmoBuffer::arc_2d

*Function*

Draw an arc, which is a part of the circumference of a circle, in 2D.

# Arguments
- `isometry` defines the translation and rotation of the arc.
  - the translation specifies the center of the arc
  - the rotation is counter-clockwise starting from `Vec2::Y`
- `arc_angle` sets the length of this arc, in radians.
- `radius` controls the distance from `position` to this arc, and thus its curvature.
- `color` sets the color to draw the arc.

# Example
```
# use bevy_gizmos::prelude::*;
# use bevy_math::prelude::*;
# use std::f32::consts::FRAC_PI_4;
# use bevy_color::palettes::basic::{GREEN, RED};
fn system(mut gizmos: Gizmos) {
    gizmos.arc_2d(Isometry2d::IDENTITY, FRAC_PI_4, 1., GREEN);

    // Arcs have 32 line-segments by default.
    // You may want to increase this for larger arcs.
    gizmos
        .arc_2d(Isometry2d::IDENTITY, FRAC_PI_4, 5., RED)
        .resolution(64);
}
# bevy_ecs::system::assert_is_system(system);
```

```rust
fn arc_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, arc_angle: f32, radius: f32, color: impl Trait) -> Arc2dBuilder<Config, Clear>
```



## bevy_gizmos::gizmos::GizmoBuffer::arrow

*Function*

Draw an arrow in 3D, from `start` to `end`. Has four tips for convenient viewing from any direction.

# Example
```
# use bevy_gizmos::prelude::*;
# use bevy_math::prelude::*;
# use bevy_color::palettes::basic::GREEN;
fn system(mut gizmos: Gizmos) {
    gizmos.arrow(Vec3::ZERO, Vec3::ONE, GREEN);
}
# bevy_ecs::system::assert_is_system(system);
```

```rust
fn arrow<impl Into<Color>>(self: & mut Self, start: Vec3, end: Vec3, color: impl Trait) -> ArrowBuilder<Config, Clear>
```



## bevy_gizmos::gizmos::GizmoBuffer::arrow_2d

*Function*

Draw an arrow in 2D (on the xy plane), from `start` to `end`.

# Example
```
# use bevy_gizmos::prelude::*;
# use bevy_math::prelude::*;
# use bevy_color::palettes::basic::GREEN;
fn system(mut gizmos: Gizmos) {
    gizmos.arrow_2d(Vec2::ZERO, Vec2::X, GREEN);
}
# bevy_ecs::system::assert_is_system(system);
```

```rust
fn arrow_2d<impl Into<Color>>(self: & mut Self, start: Vec2, end: Vec2, color: impl Trait) -> ArrowBuilder<Config, Clear>
```



## bevy_gizmos::gizmos::GizmoBuffer::circle

*Function*

Draw a circle in 3D with the given `isometry` applied.

If `isometry == Isometry3d::IDENTITY` then

- the center is at `Vec3::ZERO`
- the radius is aligned with the `Vec3::X` and `Vec3::Y` axes.

# Example
```
# use bevy_gizmos::prelude::*;
# use bevy_math::prelude::*;
# use bevy_color::palettes::basic::{RED, GREEN};
fn system(mut gizmos: Gizmos) {
    gizmos.circle(Isometry3d::IDENTITY, 1., GREEN);

    // Circles have 32 line-segments by default.
    // You may want to increase this for larger circles.
    gizmos
        .circle(Isometry3d::IDENTITY, 5., RED)
        .resolution(64);
}
# bevy_ecs::system::assert_is_system(system);
```

```rust
fn circle<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, radius: f32, color: impl Trait) -> EllipseBuilder<Config, Clear>
```



## bevy_gizmos::gizmos::GizmoBuffer::circle_2d

*Function*

Draw a circle in 2D with the given `isometry` applied.

If `isometry == Isometry2d::IDENTITY` then

- the center is at `Vec2::ZERO`
- the radius is aligned with the `Vec2::X` and `Vec2::Y` axes.

# Example
```
# use bevy_gizmos::prelude::*;
# use bevy_math::prelude::*;
# use bevy_color::palettes::basic::{RED, GREEN};
fn system(mut gizmos: Gizmos) {
    gizmos.circle_2d(Isometry2d::IDENTITY, 1., GREEN);

    // Circles have 32 line-segments by default.
    // You may want to increase this for larger circles.
    gizmos
        .circle_2d(Isometry2d::IDENTITY, 5., RED)
        .resolution(64);
}
# bevy_ecs::system::assert_is_system(system);
```

```rust
fn circle_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, radius: f32, color: impl Trait) -> Ellipse2dBuilder<Config, Clear>
```



## bevy_gizmos::gizmos::GizmoBuffer::cross

*Function*

Draw a cross in 3D with the given `isometry` applied.

If `isometry == Isometry3d::IDENTITY` then

- the center is at `Vec3::ZERO`
- the `half_size`s are aligned with the `Vec3::X`, `Vec3::Y` and `Vec3::Z` axes.

# Example
```
# use bevy_gizmos::prelude::*;
# use bevy_math::prelude::*;
# use bevy_color::palettes::basic::WHITE;
fn system(mut gizmos: Gizmos) {
    gizmos.cross(Isometry3d::IDENTITY, 0.5, WHITE);
}
# bevy_ecs::system::assert_is_system(system);
```

```rust
fn cross<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, half_size: f32, color: impl Trait)
```



## bevy_gizmos::gizmos::GizmoBuffer::cross_2d

*Function*

Draw a cross in 2D with the given `isometry` applied.

If `isometry == Isometry2d::IDENTITY` then

- the center is at `Vec3::ZERO`
- the `half_size`s are aligned with the `Vec3::X` and `Vec3::Y` axes.

# Example
```
# use bevy_gizmos::prelude::*;
# use bevy_math::prelude::*;
# use bevy_color::palettes::basic::WHITE;
fn system(mut gizmos: Gizmos) {
    gizmos.cross_2d(Isometry2d::IDENTITY, 0.5, WHITE);
}
# bevy_ecs::system::assert_is_system(system);
```

```rust
fn cross_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, half_size: f32, color: impl Trait)
```



## bevy_gizmos::gizmos::GizmoBuffer::curve_2d

*Function*

Draw a curve, at the given time points, sampling in 2D.

Samples of time points outside of the curve's domain will be filtered out and won't
contribute to the rendering. If you wish to render the curve outside of its domain you need
to create a new curve with an extended domain.

# Arguments
- `curve_2d` some type that implements the [`Curve`] trait and samples `Vec2`s
- `times` some iterable type yielding `f32` which will be used for sampling the curve
- `color` the color of the curve

# Example
```
# use bevy_gizmos::prelude::*;
# use bevy_math::prelude::*;
# use bevy_curve::prelude::*;
# use bevy_color::palettes::basic::{RED};
fn system(mut gizmos: Gizmos) {
    let domain = Interval::UNIT;
    let curve = FunctionCurve::new(domain, |t| Vec2::from(t.sin_cos()));
    gizmos.curve_2d(curve, (0..=100).map(|n| n as f32 / 100.0), RED);
}
# bevy_ecs::system::assert_is_system(system);
```

```rust
fn curve_2d<impl Curve<Vec2>, impl IntoIterator<Item = f32>, impl Into<Color>>(self: & mut Self, curve_2d: impl Trait, times: impl Trait, color: impl Trait)
```



## bevy_gizmos::gizmos::GizmoBuffer::curve_3d

*Function*

Draw a curve, at the given time points, sampling in 3D.

Samples of time points outside of the curve's domain will be filtered out and won't
contribute to the rendering. If you wish to render the curve outside of its domain you need
to create a new curve with an extended domain.

# Arguments
- `curve_3d` some type that implements the [`Curve`] trait and samples `Vec3`s
- `times` some iterable type yielding `f32` which will be used for sampling the curve
- `color` the color of the curve

# Example
```
# use bevy_gizmos::prelude::*;
# use bevy_math::prelude::*;
# use bevy_curve::prelude::*;
# use bevy_color::palettes::basic::{RED};
fn system(mut gizmos: Gizmos) {
    let domain = Interval::UNIT;
    let curve = FunctionCurve::new(domain, |t| {
        let (x,y) = t.sin_cos();
        Vec3::new(x, y, t)
    });
    gizmos.curve_3d(curve, (0..=100).map(|n| n as f32 / 100.0), RED);
}
# bevy_ecs::system::assert_is_system(system);
```

```rust
fn curve_3d<impl Curve<Vec3>, impl IntoIterator<Item = f32>, impl Into<Color>>(self: & mut Self, curve_3d: impl Trait, times: impl Trait, color: impl Trait)
```



## bevy_gizmos::gizmos::GizmoBuffer::ellipse

*Function*

Draw an ellipse in 3D with the given `isometry` applied.

If `isometry == Isometry3d::IDENTITY` then

- the center is at `Vec3::ZERO`
- the `half_sizes` are aligned with the `Vec3::X` and `Vec3::Y` axes.

# Example
```
# use bevy_gizmos::prelude::*;
# use bevy_math::prelude::*;
# use bevy_color::palettes::basic::{RED, GREEN};
fn system(mut gizmos: Gizmos) {
    gizmos.ellipse(Isometry3d::IDENTITY, Vec2::new(1., 2.), GREEN);

    // Ellipses have 32 line-segments by default.
    // You may want to increase this for larger ellipses.
    gizmos
        .ellipse(Isometry3d::IDENTITY, Vec2::new(5., 1.), RED)
        .resolution(64);
}
# bevy_ecs::system::assert_is_system(system);
```

```rust
fn ellipse<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, half_size: Vec2, color: impl Trait) -> EllipseBuilder<Config, Clear>
```



## bevy_gizmos::gizmos::GizmoBuffer::ellipse_2d

*Function*

Draw an ellipse in 2D with the given `isometry` applied.

If `isometry == Isometry2d::IDENTITY` then

- the center is at `Vec2::ZERO`
- the `half_sizes` are aligned with the `Vec2::X` and `Vec2::Y` axes.

# Example
```
# use bevy_gizmos::prelude::*;
# use bevy_math::prelude::*;
# use bevy_color::palettes::basic::{RED, GREEN};
fn system(mut gizmos: Gizmos) {
    gizmos.ellipse_2d(Isometry2d::from_rotation(Rot2::degrees(180.0)), Vec2::new(2., 1.), GREEN);

    // Ellipses have 32 line-segments by default.
    // You may want to increase this for larger ellipses.
    gizmos
        .ellipse_2d(Isometry2d::from_rotation(Rot2::degrees(180.0)), Vec2::new(5., 1.), RED)
        .resolution(64);
}
# bevy_ecs::system::assert_is_system(system);
```

```rust
fn ellipse_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, half_size: Vec2, color: impl Trait) -> Ellipse2dBuilder<Config, Clear>
```



## bevy_gizmos::gizmos::GizmoBuffer::grid

*Function*

Draw a 2D grid in 3D.

The grid's default orientation aligns with the XY-plane.

# Arguments

- `isometry` defines the translation and rotation of the grid.
  - the translation specifies the center of the grid
  - defines the orientation of the grid, by default we assume the grid is contained in a
    plane parallel to the XY plane
- `cell_count`: defines the amount of cells in the x and y axes
- `spacing`: defines the distance between cells along the x and y axes
- `color`: color of the grid

# Builder methods

- The skew of the grid can be adjusted using the `.skew(...)`, `.skew_x(...)` or `.skew_y(...)` methods. They behave very similar to their CSS equivalents.
- All outer edges can be toggled on or off using `.outer_edges(...)`. Alternatively you can use `.outer_edges_x(...)` or `.outer_edges_y(...)` to toggle the outer edges along an axis.

# Example
```
# use bevy_gizmos::prelude::*;
# use bevy_math::prelude::*;
# use bevy_color::palettes::basic::GREEN;
fn system(mut gizmos: Gizmos) {
    gizmos.grid(
        Isometry3d::IDENTITY,
        UVec2::new(10, 10),
        Vec2::splat(2.),
        GREEN
        )
        .skew_x(0.25)
        .outer_edges();
}
# bevy_ecs::system::assert_is_system(system);
```

```rust
fn grid<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, cell_count: UVec2, spacing: Vec2, color: impl Trait) -> GridBuilder2d<Config, Clear>
```



## bevy_gizmos::gizmos::GizmoBuffer::grid_2d

*Function*

Draw a grid in 2D.

# Arguments

- `isometry` defines the translation and rotation of the grid.
  - the translation specifies the center of the grid
  - defines the orientation of the grid, by default we assume the grid is aligned with all axes
- `cell_count`: defines the amount of cells in the x and y axes
- `spacing`: defines the distance between cells along the x and y axes
- `color`: color of the grid

# Builder methods

- The skew of the grid can be adjusted using the `.skew(...)`, `.skew_x(...)` or `.skew_y(...)` methods. They behave very similar to their CSS equivalents.
- All outer edges can be toggled on or off using `.outer_edges(...)`. Alternatively you can use `.outer_edges_x(...)` or `.outer_edges_y(...)` to toggle the outer edges along an axis.

# Example
```
# use bevy_gizmos::prelude::*;
# use bevy_math::prelude::*;
# use bevy_color::palettes::basic::GREEN;
fn system(mut gizmos: Gizmos) {
    gizmos.grid_2d(
        Isometry2d::IDENTITY,
        UVec2::new(10, 10),
        Vec2::splat(1.),
        GREEN
        )
        .skew_x(0.25)
        .outer_edges();
}
# bevy_ecs::system::assert_is_system(system);
```

```rust
fn grid_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, cell_count: UVec2, spacing: Vec2, color: impl Trait) -> GridBuilder2d<Config, Clear>
```



## bevy_gizmos::gizmos::GizmoBuffer::grid_3d

*Function*

Draw a 3D grid of voxel-like cells.

# Arguments

- `isometry` defines the translation and rotation of the grid.
  - the translation specifies the center of the grid
  - defines the orientation of the grid, by default we assume the grid is aligned with all axes
- `cell_count`: defines the amount of cells in the x, y and z axes
- `spacing`: defines the distance between cells along the x, y and z axes
- `color`: color of the grid

# Builder methods

- The skew of the grid can be adjusted using the `.skew(...)`, `.skew_x(...)`, `.skew_y(...)` or  `.skew_z(...)` methods. They behave very similar to their CSS equivalents.
- All outer edges can be toggled on or off using `.outer_edges(...)`. Alternatively you can use `.outer_edges_x(...)`, `.outer_edges_y(...)` or `.outer_edges_z(...)` to toggle the outer edges along an axis.

# Example
```
# use bevy_gizmos::prelude::*;
# use bevy_math::prelude::*;
# use bevy_color::palettes::basic::GREEN;
fn system(mut gizmos: Gizmos) {
    gizmos.grid_3d(
        Isometry3d::IDENTITY,
        UVec3::new(10, 2, 10),
        Vec3::splat(2.),
        GREEN
        )
        .skew_x(0.25)
        .outer_edges();
}
# bevy_ecs::system::assert_is_system(system);
```

```rust
fn grid_3d<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, cell_count: UVec3, spacing: Vec3, color: impl Trait) -> GridBuilder3d<Config, Clear>
```



## bevy_gizmos::gizmos::GizmoBuffer::rounded_cuboid

*Function*

Draw a wireframe cuboid with rounded corners in 3D.

# Arguments

- `isometry` defines the translation and rotation of the cuboid.
  - the translation specifies the center of the cuboid
  - defines orientation of the cuboid, by default we assume the cuboid aligned with all axes.
- `size`: defines the size of the cuboid. This refers to the 'outer size', similar to a bounding box.
- `color`: color of the cuboid

# Builder methods

- The edge radius can be adjusted with the `.edge_radius(...)` method.
- The resolution of the arcs at each edge (i.e. the level of detail) can be adjusted with the
  `.arc_resolution(...)` method.

# Example
```
# use bevy_gizmos::prelude::*;
# use bevy_math::prelude::*;
# use bevy_color::palettes::css::GREEN;
fn system(mut gizmos: Gizmos) {
    gizmos.rounded_cuboid(
        Isometry3d::IDENTITY,
        Vec3::ONE,
        GREEN
        )
        .edge_radius(0.25)
        .arc_resolution(10);
}
# bevy_ecs::system::assert_is_system(system);
```

```rust
fn rounded_cuboid<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, size: Vec3, color: impl Trait) -> RoundedCuboidBuilder<Config, Clear>
```



## bevy_gizmos::gizmos::GizmoBuffer::rounded_rect

*Function*

Draw a wireframe rectangle with rounded corners in 3D.

# Arguments

- `isometry` defines the translation and rotation of the rectangle.
  - the translation specifies the center of the rectangle
  - defines orientation of the rectangle, by default we assume the rectangle is contained in
    a plane parallel to the XY plane.
- `size`: defines the size of the rectangle. This refers to the 'outer size', similar to a bounding box.
- `color`: color of the rectangle

# Builder methods

- The corner radius can be adjusted with the `.corner_radius(...)` method.
- The resolution of the arcs at each corner (i.e. the level of detail) can be adjusted with the
  `.arc_resolution(...)` method.

# Example
```
# use bevy_gizmos::prelude::*;
# use bevy_math::prelude::*;
# use bevy_color::palettes::css::GREEN;
fn system(mut gizmos: Gizmos) {
    gizmos.rounded_rect(
        Isometry3d::IDENTITY,
        Vec2::ONE,
        GREEN
        )
        .corner_radius(0.25)
        .arc_resolution(10);
}
# bevy_ecs::system::assert_is_system(system);
```

```rust
fn rounded_rect<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, size: Vec2, color: impl Trait) -> RoundedRectBuilder<Config, Clear>
```



## bevy_gizmos::gizmos::GizmoBuffer::rounded_rect_2d

*Function*

Draw a wireframe rectangle with rounded corners in 2D.

# Arguments

- `isometry` defines the translation and rotation of the rectangle.
  - the translation specifies the center of the rectangle
  - defines orientation of the rectangle, by default we assume the rectangle aligned with all axes.
- `size`: defines the size of the rectangle. This refers to the 'outer size', similar to a bounding box.
- `color`: color of the rectangle

# Builder methods

- The corner radius can be adjusted with the `.corner_radius(...)` method.
- The resolution of the arcs at each corner (i.e. the level of detail) can be adjusted with the
  `.arc_resolution(...)` method.

# Example
```
# use bevy_gizmos::prelude::*;
# use bevy_math::prelude::*;
# use bevy_color::palettes::css::GREEN;
fn system(mut gizmos: Gizmos) {
    gizmos.rounded_rect_2d(
        Isometry2d::IDENTITY,
        Vec2::ONE,
        GREEN
        )
        .corner_radius(0.25)
        .arc_resolution(10);
}
# bevy_ecs::system::assert_is_system(system);
```

```rust
fn rounded_rect_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, size: Vec2, color: impl Trait) -> RoundedRectBuilder<Config, Clear>
```



## bevy_gizmos::gizmos::GizmoBuffer::sphere

*Function*

Draw a wireframe sphere in 3D made out of 3 circles around the axes with the given
`isometry` applied.

If `isometry == Isometry3d::IDENTITY` then

- the center is at `Vec3::ZERO`
- the 3 circles are in the XY, YZ and XZ planes.

# Example
```
# use bevy_gizmos::prelude::*;
# use bevy_math::prelude::*;
# use bevy_color::Color;
fn system(mut gizmos: Gizmos) {
    gizmos.sphere(Isometry3d::IDENTITY, 1., Color::BLACK);

    // Each circle has 32 line-segments by default.
    // You may want to increase this for larger spheres.
    gizmos
        .sphere(Isometry3d::IDENTITY, 5., Color::BLACK)
        .resolution(64);
}
# bevy_ecs::system::assert_is_system(system);
```

```rust
fn sphere<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, radius: f32, color: impl Trait) -> SphereBuilder<Config, Clear>
```



