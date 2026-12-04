**bevy_curve > cubic_splines > CubicSegment**

# Module: cubic_splines::CubicSegment

## Contents

**Functions**

- [`new_bezier_easing`](#new_bezier_easing) - Construct a cubic Bezier curve for animation easing, with control points `p1` and `p2`. A

---

## bevy_curve::cubic_splines::CubicSegment::new_bezier_easing

*Function*

Construct a cubic Bezier curve for animation easing, with control points `p1` and `p2`. A
cubic Bezier easing curve has control point `p0` at (0, 0) and `p3` at (1, 1), leaving only
`p1` and `p2` as the remaining degrees of freedom. The first and last control points are
fixed to ensure the animation begins at 0, and ends at 1.

This is a very common tool for UI animations that accelerate and decelerate smoothly. For
example, the ubiquitous "ease-in-out" is defined as `(0.25, 0.1), (0.25, 1.0)`.

```rust
fn new_bezier_easing<impl Into<Vec2>, impl Into<Vec2>>(p1: impl Trait, p2: impl Trait) -> Self
```



