**bevy_camera > primitives > Aabb**

# Module: primitives::Aabb

## Contents

**Functions**

- [`is_in_half_space`](#is_in_half_space) - Check if the AABB is at the front side of the bisecting plane.

---

## bevy_camera::primitives::Aabb::is_in_half_space

*Function*

Check if the AABB is at the front side of the bisecting plane.
Referenced from: [AABB Plane intersection](https://gdbooks.gitbooks.io/3dcollisions/content/Chapter2/static_aabb_plane.html)

```rust
fn is_in_half_space(self: &Self, half_space: &HalfSpace, world_from_local: &Affine3A) -> bool
```



