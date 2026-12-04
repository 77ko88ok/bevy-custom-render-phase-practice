**bevy_curve**

# Module: bevy_curve

## Contents

**Modules**

- [`adaptors`](#adaptors) - Adaptors used by the Curve API for transforming and combining curves together.
- [`cores`](#cores) - Core data structures to be used internally in Curve implementations, encapsulating storage
- [`cubic_splines`](#cubic_splines) - Provides types for building cubic splines for rendering curves and use with animation easing.
- [`derivatives`](#derivatives) - This module holds traits related to extracting derivatives from curves. In
- [`easing`](#easing) - Module containing different easing functions.
- [`interval`](#interval) - The [`Interval`] type for nonempty intervals used by the [`Curve`](super::Curve) trait.
- [`iterable`](#iterable) - Iterable curves, which sample in the form of an iterator in order to support `Vec`-like
- [`prelude`](#prelude) - The curve prelude.
- [`sample_curves`](#sample_curves) - Sample-interpolated curves constructed using the [`Curve`] API.

---

## Module: adaptors

Adaptors used by the Curve API for transforming and combining curves together.



## Module: cores

Core data structures to be used internally in Curve implementations, encapsulating storage
and access patterns for reuse.

The `Core` types here expose their fields publicly so that it is easier to manipulate and
extend them, but in doing so, you must maintain the invariants of those fields yourself. The
provided methods all maintain the invariants, so this is only a concern if you manually mutate
the fields.



## Module: cubic_splines

Provides types for building cubic splines for rendering curves and use with animation easing.



## Module: derivatives

This module holds traits related to extracting derivatives from curves. In
applications, the derivatives of interest are chiefly the first and second;
in this module, these are provided by the traits [`CurveWithDerivative`]
and [`CurveWithTwoDerivatives`].

These take ownership of the curve they are used on by default, so that
the resulting output may be used in more durable contexts. For example,
`CurveWithDerivative<T>` is not dyn-compatible, but `Curve<WithDerivative<T>>`
is, so if such a curve needs to be stored in a dynamic context, calling
[`with_derivative`] and then placing the result in a
`Box<Curve<WithDerivative<T>>>` is sensible.

On the other hand, in more transient contexts, consuming a value merely to
sample derivatives is inconvenient, and in these cases, it is recommended
to use [`by_ref`] when possible to create a referential curve first, retaining
liveness of the original.

This module also holds the [`SampleDerivative`] and [`SampleTwoDerivatives`]
traits, which can be used to easily implement `CurveWithDerivative` and its
counterpart.

[`with_derivative`]: CurveWithDerivative::with_derivative
[`by_ref`]: crate::CurveExt::by_ref



## Module: easing

Module containing different easing functions.

An easing function is a [`Curve`] that's used to transition between two
values. It takes a time parameter, where a time of zero means the start of
the transition and a time of one means the end.

Easing functions come in a variety of shapes - one might [transition smoothly],
while another might have a [bouncing motion].

There are several ways to use easing functions. The simplest option is a
struct thats represents a single easing function, like [`SmoothStepCurve`]
and [`StepsCurve`]. These structs can only transition from a value of zero
to a value of one.

```
# use bevy_math::prelude::*;
# use bevy_curve::prelude::*;
# let time = 0.0;
let smoothed_value = SmoothStepCurve.sample(time);
```

```
# use bevy_math::prelude::*;
# use bevy_curve::prelude::*;
# let time = 0.0;
let stepped_value = StepsCurve(5, JumpAt::Start).sample(time);
```

Another option is [`EaseFunction`]. Unlike the single function structs,
which require you to choose a function at compile time, `EaseFunction` lets
you choose at runtime. It can also be serialized.

```
# use bevy_math::prelude::*;
# use bevy_curve::prelude::*;
# let time = 0.0;
# let make_it_smooth = false;
let mut curve = EaseFunction::Linear;

if make_it_smooth {
    curve = EaseFunction::SmoothStep;
}

let value = curve.sample(time);
```

The final option is [`EasingCurve`]. This lets you transition between any
two values - not just zero to one. `EasingCurve` can use any value that
implements the [`Ease`] trait, including vectors and directions.

```
# use bevy_math::prelude::*;
# use bevy_curve::prelude::*;
# let time = 0.0;
// Make a curve that smoothly transitions between two positions.
let start_position = vec2(1.0, 2.0);
let end_position = vec2(5.0, 10.0);
let curve = EasingCurve::new(start_position, end_position, EaseFunction::SmoothStep);

let smoothed_position = curve.sample(time);
```

Like `EaseFunction`, the values and easing function of `EasingCurve` can be
chosen at runtime and serialized.

[transition smoothly]: `SmoothStepCurve`
[bouncing motion]: `BounceInCurve`
[`sample`]: `Curve::sample`
[`sample_clamped`]: `Curve::sample_clamped`
[`sample_unchecked`]: `Curve::sample_unchecked`




## Module: interval

The [`Interval`] type for nonempty intervals used by the [`Curve`](super::Curve) trait.



## Module: iterable

Iterable curves, which sample in the form of an iterator in order to support `Vec`-like
output whose length cannot be known statically.



## Module: prelude

The curve prelude.

This includes the most common types in this crate, re-exported for your convenience.



## Module: sample_curves

Sample-interpolated curves constructed using the [`Curve`] API.



