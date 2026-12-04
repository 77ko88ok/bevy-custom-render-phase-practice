**bevy_shape > dim3 > InfinitePlane3d**

# Module: dim3::InfinitePlane3d

## Contents

**Functions**

- [`isometries_xy`](#isometries_xy) - Computes both [isometries] which transforms points from the plane in 3D space with the

---

## bevy_shape::dim3::InfinitePlane3d::isometries_xy

*Function*

Computes both [isometries] which transforms points from the plane in 3D space with the
given `origin` to the XY-plane and back.

[isometries]: `Isometry3d`

# Example

The projection and its inverse can be used to run 2D algorithms on flat shapes in 3D. The
workflow would usually look like this:

```
# use bevy_math::{Vec3, Dir3};
# use bevy_shape::InfinitePlane3d;

let triangle_3d @ [a, b, c] = [Vec3::X, Vec3::Y, Vec3::Z];
let center = (a + b + c) / 3.0;

let plane = InfinitePlane3d::new(Vec3::ONE);

let (to_xy, from_xy) = plane.isometries_xy(center);

let triangle_2d = triangle_3d.map(|vec3| to_xy * vec3).map(|vec3| vec3.truncate());

// apply some algorithm to `triangle_2d`

let triangle_3d = triangle_2d.map(|vec2| vec2.extend(0.0)).map(|vec3| from_xy * vec3);
```

```rust
fn isometries_xy(self: &Self, origin: Vec3) -> (Isometry3d, Isometry3d)
```



