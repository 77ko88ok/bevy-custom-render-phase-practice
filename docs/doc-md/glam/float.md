**glam > float**

# Module: float

## Contents

**Traits**

- [`FloatExt`](#floatext) - A trait for extending [`prim@f32`] and [`prim@f64`] with extra methods.

---

## glam::float::FloatExt

*Trait*

A trait for extending [`prim@f32`] and [`prim@f64`] with extra methods.

**Methods:**

- `lerp`: Performs a linear interpolation between `self` and `rhs` based on the value `s`, using the
- `inverse_lerp`: Returns `v` normalized to the range `[a, b]`.
- `smoothstep`: Performs Hermite interpolation between `0.0` and `1.0` using `x` normalized to `[edge0, edge1]`.
- `remap`: Remap `self` from the input range to the output range.
- `fract_gl`: Returns the fractional part of the input as `self - self.floor()`.
- `step`: Returns `0.0` if `value < self` and 1.0 otherwise.
- `saturate`: Returns `self` clamped within the range `[0.0, 1.0]`
- `move_towards`: Moves `self` towards `rhs` by at most the distance `d`.



