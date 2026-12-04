**bevy_gizmos > circles**

# Module: circles

## Contents

**Structs**

- [`Ellipse2dBuilder`](#ellipse2dbuilder) - A builder returned by [`GizmoBuffer::ellipse_2d`].
- [`EllipseBuilder`](#ellipsebuilder) - A builder returned by [`GizmoBuffer::ellipse`].
- [`SphereBuilder`](#spherebuilder) - A builder returned by [`GizmoBuffer::sphere`].

---

## bevy_gizmos::circles::Ellipse2dBuilder

*Struct*

A builder returned by [`GizmoBuffer::ellipse_2d`].

**Generic Parameters:**
- 'a
- Config
- Clear

**Methods:**

- `fn resolution(self: Self, resolution: u32) -> Self` - Set the number of line-segments used to approximate the geometry of this ellipse.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)` - Set the number of line-segments for this ellipse.



## bevy_gizmos::circles::EllipseBuilder

*Struct*

A builder returned by [`GizmoBuffer::ellipse`].

**Generic Parameters:**
- 'a
- Config
- Clear

**Methods:**

- `fn resolution(self: Self, resolution: u32) -> Self` - Set the number of lines used to approximate the geometry of this ellipse.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



## bevy_gizmos::circles::SphereBuilder

*Struct*

A builder returned by [`GizmoBuffer::sphere`].

**Generic Parameters:**
- 'a
- Config
- Clear

**Methods:**

- `fn resolution(self: Self, resolution: u32) -> Self` - Set the number of line-segments used to approximate the sphere geometry.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



