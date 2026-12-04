**glam > f32 > affine3a > Affine3A**

# Module: f32::affine3a::Affine3A

## Contents

**Functions**

- [`transform_point3`](#transform_point3) - Transforms the given 3D points, applying shear, scale, rotation and translation.
- [`transform_point3a`](#transform_point3a) - Transforms the given [`Vec3A`], applying shear, scale, rotation and translation.

---

## glam::f32::affine3a::Affine3A::transform_point3

*Function*

Transforms the given 3D points, applying shear, scale, rotation and translation.

```rust
fn transform_point3(self: &Self, rhs: Vec3) -> Vec3
```



## glam::f32::affine3a::Affine3A::transform_point3a

*Function*

Transforms the given [`Vec3A`], applying shear, scale, rotation and translation.

```rust
fn transform_point3a(self: &Self, rhs: Vec3A) -> Vec3A
```



