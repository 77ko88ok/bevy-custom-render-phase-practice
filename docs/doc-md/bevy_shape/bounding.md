**bevy_shape > bounding**

# Module: bounding

## Contents

**Traits**

- [`BoundingVolume`](#boundingvolume) - A trait that generalizes different bounding volumes.
- [`IntersectsVolume`](#intersectsvolume) - A trait that generalizes intersection tests against a volume.

---

## bevy_shape::bounding::BoundingVolume

*Trait*

A trait that generalizes different bounding volumes.
Bounding volumes are simplified shapes that are used to get simpler ways to check for
overlapping elements or finding intersections.

This trait supports both 2D and 3D bounding shapes.

**Methods:**

- `Translation`: The position type used for the volume. This should be `Vec2` for 2D and `Vec3` for 3D.
- `Rotation`: The rotation type used for the volume. This should be `Rot2` for 2D and `Quat` for 3D.
- `HalfSize`: The type used for the size of the bounding volume. Usually a half size. For example an
- `center`: Returns the center of the bounding volume.
- `half_size`: Returns the half size of the bounding volume.
- `visible_area`: Computes the visible surface area of the bounding volume.
- `contains`: Checks if this bounding volume contains another one.
- `merge`: Computes the smallest bounding volume that contains both `self` and `other`.
- `grow`: Increases the size of the bounding volume in each direction by the given amount.
- `shrink`: Decreases the size of the bounding volume in each direction by the given amount.
- `scale_around_center`: Scale the size of the bounding volume around its center by the given amount
- `transformed_by`: Transforms the bounding volume by first rotating it around the origin and then applying a translation.
- `transform_by`: Transforms the bounding volume by first rotating it around the origin and then applying a translation.
- `translated_by`: Translates the bounding volume by the given translation.
- `translate_by`: Translates the bounding volume by the given translation.
- `rotated_by`: Rotates the bounding volume around the origin by the given rotation.
- `rotate_by`: Rotates the bounding volume around the origin by the given rotation.



## bevy_shape::bounding::IntersectsVolume

*Trait*

A trait that generalizes intersection tests against a volume.
Intersection tests can be used for a variety of tasks, for example:
- Raycasting
- Testing for overlap
- Checking if an object is within the view frustum of a camera

**Methods:**

- `intersects`: Check if a volume intersects with this intersection test



