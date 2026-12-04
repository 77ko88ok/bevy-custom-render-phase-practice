**bevy_render > render_phase > rangefinder**

# Module: render_phase::rangefinder

## Contents

**Structs**

- [`ViewRangefinder3d`](#viewrangefinder3d) - A distance calculator for the draw order of [`PhaseItem`](crate::render_phase::PhaseItem)s.

---

## bevy_render::render_phase::rangefinder::ViewRangefinder3d

*Struct*

A distance calculator for the draw order of [`PhaseItem`](crate::render_phase::PhaseItem)s.

**Methods:**

- `fn from_world_from_view(world_from_view: &Affine3A) -> ViewRangefinder3d` - Creates a 3D rangefinder for a view matrix.
- `fn distance(self: &Self, position: &Vec3) -> f32` - Calculates the distance, or view-space `Z` value, for the given world-space `position`.



