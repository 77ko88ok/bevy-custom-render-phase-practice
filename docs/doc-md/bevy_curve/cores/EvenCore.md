**bevy_curve > cores > EvenCore**

# Module: cores::EvenCore

## Contents

**Functions**

- [`domain`](#domain) - The domain of the curve derived from this core.
- [`new`](#new) - Create a new [`EvenCore`] from the specified `domain` and `samples`. The samples are
- [`sample_interp`](#sample_interp) - Given a time `t`, obtain a [`InterpolationDatum`] which governs how interpolation might recover
- [`sample_with`](#sample_with) - Obtain a value from the held samples using the given `interpolation` to interpolate

---

## bevy_curve::cores::EvenCore::domain

*Function*

The domain of the curve derived from this core.

```rust
fn domain(self: &Self) -> Interval
```



## bevy_curve::cores::EvenCore::new

*Function*

Create a new [`EvenCore`] from the specified `domain` and `samples`. The samples are
regarded to be evenly spaced within the given domain interval, so that the outermost
samples form the boundary of that interval. An error is returned if there are not at
least 2 samples or if the given domain is unbounded.

```rust
fn new<impl IntoIterator<Item = T>>(domain: Interval, samples: impl Trait) -> Result<Self, EvenCoreError>
```



## bevy_curve::cores::EvenCore::sample_interp

*Function*

Given a time `t`, obtain a [`InterpolationDatum`] which governs how interpolation might recover
a sample at time `t`. For example, when a [`Between`] value is returned, its contents can
be used to interpolate between the two contained values with the given parameter. The other
variants give additional context about where the value is relative to the family of samples.

[`Between`]: `InterpolationDatum::Between`

```rust
fn sample_interp(self: &Self, t: f32) -> InterpolationDatum<&T>
```



## bevy_curve::cores::EvenCore::sample_with

*Function*

Obtain a value from the held samples using the given `interpolation` to interpolate
between adjacent samples.

The interpolation takes two values by reference together with a scalar parameter and
produces an owned value. The expectation is that `interpolation(&x, &y, 0.0)` and
`interpolation(&x, &y, 1.0)` are equivalent to `x` and `y` respectively.

```rust
fn sample_with<I>(self: &Self, t: f32, interpolation: I) -> T
```



