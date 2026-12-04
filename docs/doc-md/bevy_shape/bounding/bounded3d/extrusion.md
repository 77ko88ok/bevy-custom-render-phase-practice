**bevy_shape > bounding > bounded3d > extrusion**

# Module: bounding::bounded3d::extrusion

## Contents

**Traits**

- [`BoundedExtrusion`](#boundedextrusion) - A trait implemented on 2D shapes which determines the 3D bounding volumes of their extrusions.

---

## bevy_shape::bounding::bounded3d::extrusion::BoundedExtrusion

*Trait*

A trait implemented on 2D shapes which determines the 3D bounding volumes of their extrusions.

Since default implementations can be inferred from 2D bounding volumes, this allows a `Bounded2d`
implementation on some shape `MyShape` to be extrapolated to a `Bounded3d` implementation on
`Extrusion<MyShape>` without supplying any additional data; e.g.:
`impl BoundedExtrusion for MyShape {}`

**Methods:**

- `extrusion_aabb_3d`: Get an axis-aligned bounding box for an extrusion with this shape as a base and the given `half_depth`, transformed by the given `translation` and `rotation`.
- `extrusion_bounding_sphere`: Get a bounding sphere for an extrusion of the `base_shape` with the given `half_depth` with the given translation and rotation



