**bevy_gizmos > arcs**

# Module: arcs

## Contents

**Structs**

- [`Arc2dBuilder`](#arc2dbuilder) - A builder returned by [`GizmoBuffer::arc_2d`].
- [`Arc3dBuilder`](#arc3dbuilder) - A builder returned by [`GizmoBuffer::arc_2d`].

---

## bevy_gizmos::arcs::Arc2dBuilder

*Struct*

A builder returned by [`GizmoBuffer::arc_2d`].

**Generic Parameters:**
- 'a
- Config
- Clear

**Methods:**

- `fn resolution(self: Self, resolution: u32) -> Self` - Set the number of lines used to approximate the geometry of this arc.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



## bevy_gizmos::arcs::Arc3dBuilder

*Struct*

A builder returned by [`GizmoBuffer::arc_2d`].

**Generic Parameters:**
- 'a
- Config
- Clear

**Methods:**

- `fn resolution(self: Self, resolution: u32) -> Self` - Set the number of lines for this arc.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



