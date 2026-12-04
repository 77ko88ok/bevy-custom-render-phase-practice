**bevy_curve > cores > UnevenCore**

# Module: cores::UnevenCore

## Contents

**Functions**

- [`domain`](#domain) - The domain of the curve derived from this core.
- [`new`](#new) - Create a new [`UnevenCore`]. The given samples are filtered to finite times and
- [`sample_interp`](#sample_interp) - Given a time `t`, obtain a [`InterpolationDatum`] which governs how interpolation might recover
- [`sample_with`](#sample_with) - Obtain a value from the held samples using the given `interpolation` to interpolate

---

## bevy_curve::cores::UnevenCore::domain

*Function*

The domain of the curve derived from this core.

# Panics
This method may panic if the type's invariants aren't satisfied.

```rust
fn domain(self: &Self) -> Interval
```



## bevy_curve::cores::UnevenCore::new

*Function*

Create a new [`UnevenCore`]. The given samples are filtered to finite times and
sorted internally; if there are not at least 2 valid timed samples, an error will be
returned.

```rust
fn new<impl IntoIterator<Item = (f32, T)>>(timed_samples: impl Trait) -> Result<Self, UnevenCoreError>
```



## bevy_curve::cores::UnevenCore::sample_interp

*Function*

Given a time `t`, obtain a [`InterpolationDatum`] which governs how interpolation might recover
a sample at time `t`. For example, when a [`Between`] value is returned, its contents can
be used to interpolate between the two contained values with the given parameter. The other
variants give additional context about where the value is relative to the family of samples.

[`Between`]: `InterpolationDatum::Between`

```rust
fn sample_interp(self: &Self, t: f32) -> InterpolationDatum<&T>
```



## bevy_curve::cores::UnevenCore::sample_with

*Function*

Obtain a value from the held samples using the given `interpolation` to interpolate
between adjacent samples.

The interpolation takes two values by reference together with a scalar parameter and
produces an owned value. The expectation is that `interpolation(&x, &y, 0.0)` and
`interpolation(&x, &y, 1.0)` are equivalent to `x` and `y` respectively.

```rust
fn sample_with<I>(self: &Self, t: f32, interpolation: I) -> T
```



