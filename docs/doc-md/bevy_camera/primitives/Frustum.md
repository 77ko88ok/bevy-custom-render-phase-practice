**bevy_camera > primitives > Frustum**

# Module: primitives::Frustum

## Contents

**Functions**

- [`contains_aabb`](#contains_aabb) - Check if the frustum contains the entire Axis-Aligned Bounding Box (AABB).
- [`intersects_obb`](#intersects_obb) - Checks if an Oriented Bounding Box (obb) intersects the frustum.

---

## bevy_camera::primitives::Frustum::contains_aabb

*Function*

Check if the frustum contains the entire Axis-Aligned Bounding Box (AABB).
Referenced from: [Frustum Culling](https://learnopengl.com/Guest-Articles/2021/Scene/Frustum-Culling)

```rust
fn contains_aabb(self: &Self, aabb: &Aabb, world_from_local: &Affine3A) -> bool
```



## bevy_camera::primitives::Frustum::intersects_obb

*Function*

Checks if an Oriented Bounding Box (obb) intersects the frustum.

```rust
fn intersects_obb(self: &Self, aabb: &Aabb, world_from_local: &Affine3A, intersect_near: bool, intersect_far: bool) -> bool
```



