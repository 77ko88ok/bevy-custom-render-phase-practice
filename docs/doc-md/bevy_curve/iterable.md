**bevy_curve > iterable**

# Module: iterable

## Contents

**Traits**

- [`IterableCurve`](#iterablecurve) - A curve which provides samples in the form of [`Iterator`]s.

---

## bevy_curve::iterable::IterableCurve

*Trait*

A curve which provides samples in the form of [`Iterator`]s.

This is an abstraction that provides an interface for curves which look like `Curve<Vec<T>>`
but side-stepping issues with allocation on sampling. This happens when the size of an output
array cannot be known statically.

**Methods:**

- `domain`: The interval over which this curve is parametrized.
- `sample_iter_unchecked`: Sample a point on this curve at the parameter value `t`, producing an iterator over values.
- `sample_iter_clamped`: Sample this curve at a specified time `t`, producing an iterator over sampled values.
- `sample_iter`: Sample this curve at a specified time `t`, producing an iterator over sampled values.



