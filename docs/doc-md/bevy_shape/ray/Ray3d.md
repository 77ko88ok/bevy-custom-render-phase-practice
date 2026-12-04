**bevy_shape > ray > Ray3d**

# Module: ray::Ray3d

## Contents

**Functions**

- [`get_point`](#get_point) - Returns the point at a given distance along the ray
- [`intersect_plane`](#intersect_plane) - Returns the distance to a plane if the ray intersects it
- [`plane_intersection_point`](#plane_intersection_point) - Returns the intersection point of the ray with a plane, if it exists.

---

## bevy_shape::ray::Ray3d::get_point

*Function*

Returns the point at a given distance along the ray

```rust
fn get_point(self: &Self, distance: f32) -> Vec3
```



## bevy_shape::ray::Ray3d::intersect_plane

*Function*

Returns the distance to a plane if the ray intersects it

Use [`Ray3d::plane_intersection_point`] to get the intersection point directly.

```rust
fn intersect_plane(self: &Self, plane_origin: Vec3, plane: InfinitePlane3d) -> Option<f32>
```



## bevy_shape::ray::Ray3d::plane_intersection_point

*Function*

Returns the intersection point of the ray with a plane, if it exists.

Calls [`Ray3d::get_point`] on the result of [`Ray3d::intersect_plane`].

```rust
fn plane_intersection_point(self: &Self, plane_origin: Vec3, plane: InfinitePlane3d) -> Option<Vec3>
```



