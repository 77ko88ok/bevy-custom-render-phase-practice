**hexasphere > interpolation**

# Module: interpolation

## Contents

**Functions**

- [`geometric_slerp`](#geometric_slerp)
- [`geometric_slerp_half`](#geometric_slerp_half)
- [`geometric_slerp_multiple`](#geometric_slerp_multiple)
- [`lerp`](#lerp)
- [`lerp_half`](#lerp_half)
- [`lerp_multiple`](#lerp_multiple)
- [`normalized_lerp`](#normalized_lerp)
- [`normalized_lerp_half`](#normalized_lerp_half)
- [`normalized_lerp_multiple`](#normalized_lerp_multiple)

---

## hexasphere::interpolation::geometric_slerp

*Function*


Implements spherical interpolation along the great arc created by
the initial points. This returns a new point `p` percent of the way
along that arc.

Note: `a` and `b` should both be normalized for normalized results.


```rust
fn geometric_slerp(a: glam::f32::Vec3A, b: glam::f32::Vec3A, p: f32) -> glam::f32::Vec3A
```



## hexasphere::interpolation::geometric_slerp_half

*Function*


This is an optimization for the `geometric_slerp` in the case where `p`
is `0.5` or 50%.

Note: `a` and `b` should both be normalized for normalized results.


```rust
fn geometric_slerp_half(a: glam::f32::Vec3A, b: glam::f32::Vec3A) -> glam::f32::Vec3A
```



## hexasphere::interpolation::geometric_slerp_multiple

*Function*


This is an optimization for the case where multiple points require the
calculation of varying values of `p` for the same start and end points.

See the intended use in [`BaseShape::interpolate_multiple`](crate::BaseShape::interpolate_multiple).

Note: `a` and `b` should both be normalized for normalized results.


```rust
fn geometric_slerp_multiple(a: glam::f32::Vec3A, b: glam::f32::Vec3A, indices: &[u32], points: & mut [glam::f32::Vec3A])
```



## hexasphere::interpolation::lerp

*Function*


Simple linear interpolation. No weirdness here.


```rust
fn lerp(a: glam::f32::Vec3A, b: glam::f32::Vec3A, p: f32) -> glam::f32::Vec3A
```



## hexasphere::interpolation::lerp_half

*Function*


Gives the average of the two points.


```rust
fn lerp_half(a: glam::f32::Vec3A, b: glam::f32::Vec3A) -> glam::f32::Vec3A
```



## hexasphere::interpolation::lerp_multiple

*Function*


This is provided as a plug in for people who need it, but this implements
essentially the same algorithm as `BaseShape` would without ever being
reimplemented.


```rust
fn lerp_multiple(a: glam::f32::Vec3A, b: glam::f32::Vec3A, indices: &[u32], points: & mut [glam::f32::Vec3A])
```



## hexasphere::interpolation::normalized_lerp

*Function*


Performs normalized linear interpolation. This creates distortion when
compared with spherical interpolation along an arc, however this is most
likely faster, as though this avoids expensive sin and acos calculations.


```rust
fn normalized_lerp(a: glam::f32::Vec3A, b: glam::f32::Vec3A, p: f32) -> glam::f32::Vec3A
```



## hexasphere::interpolation::normalized_lerp_half

*Function*


This is an optimization of `normalized_lerp` which avoids a multiplication.


```rust
fn normalized_lerp_half(a: glam::f32::Vec3A, b: glam::f32::Vec3A) -> glam::f32::Vec3A
```



## hexasphere::interpolation::normalized_lerp_multiple

*Function*


This is provided as a plug in for people who need it, but this implements
essentially the same algorithm as `BaseShape` would without ever being
reimplemented.


```rust
fn normalized_lerp_multiple(a: glam::f32::Vec3A, b: glam::f32::Vec3A, indices: &[u32], points: & mut [glam::f32::Vec3A])
```



