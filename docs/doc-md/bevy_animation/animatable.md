**bevy_animation > animatable**

# Module: animatable

## Contents

**Structs**

- [`BlendInput`](#blendinput) - An individual input for [`Animatable::blend`].

**Functions**

- [`interpolate_with_cubic_bezier`](#interpolate_with_cubic_bezier) - Evaluates a cubic Bézier curve at a value `t`, given two endpoints and the

**Traits**

- [`Animatable`](#animatable) - An animatable value type.

---

## bevy_animation::animatable::Animatable

*Trait*

An animatable value type.

**Methods:**

- `interpolate`: Interpolates between `a` and `b` with an interpolation factor of `time`.
- `blend`: Blends one or more values together.



## bevy_animation::animatable::BlendInput

*Struct*

An individual input for [`Animatable::blend`].

**Generic Parameters:**
- T

**Fields:**
- `weight: f32` - The individual item's weight. This may not be bound to the range `[0.0, 1.0]`.
- `value: T` - The input value to be blended.
- `additive: bool` - Whether or not to additively blend this input into the final result.



## bevy_animation::animatable::interpolate_with_cubic_bezier

*Function*

Evaluates a cubic Bézier curve at a value `t`, given two endpoints and the
derivatives at those endpoints.

The derivatives are linearly scaled by `duration`.

```rust
fn interpolate_with_cubic_bezier<T>(p0: &T, d0: &T, d3: &T, p3: &T, t: f32, duration: f32) -> T
```



