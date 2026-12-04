**bevy_curve > cubic_splines > CubicNurbs**

# Module: cubic_splines::CubicNurbs

## Contents

**Functions**

- [`open_uniform_knots`](#open_uniform_knots) - Generates open uniform knots, which makes the ends of the curve pass through the

---

## bevy_curve::cubic_splines::CubicNurbs::open_uniform_knots

*Function*

Generates open uniform knots, which makes the ends of the curve pass through the
start and end points.

The start and end knots have multiplicity 4, and intermediate knots have multiplicity 0 and
difference of 1.

Will return `None` if there are less than 4 control points.

```rust
fn open_uniform_knots(control_points: usize) -> Option<Vec<f32>>
```



