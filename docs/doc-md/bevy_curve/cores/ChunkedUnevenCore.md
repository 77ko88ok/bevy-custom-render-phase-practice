**bevy_curve > cores > ChunkedUnevenCore**

# Module: cores::ChunkedUnevenCore

## Contents

**Functions**

- [`new`](#new) - Create a new [`ChunkedUnevenCore`]. The given `times` are sorted, filtered to finite times,
- [`sample_interp`](#sample_interp) - Given a time `t`, obtain a [`InterpolationDatum`] which governs how interpolation might recover
- [`width`](#width) - The sample width: the number of values that are contained in each sample.

---

## bevy_curve::cores::ChunkedUnevenCore::new

*Function*

Create a new [`ChunkedUnevenCore`]. The given `times` are sorted, filtered to finite times,
and deduplicated. See the [type-level documentation] for more information about this type.

Produces an error in any of the following circumstances:
- `width` is zero.
- `times` has less than `2` unique valid entries.
- `values` has the incorrect length relative to `times`.

[type-level documentation]: ChunkedUnevenCore

```rust
fn new<impl IntoIterator<Item = f32>, impl IntoIterator<Item = T>>(times: impl Trait, values: impl Trait, width: usize) -> Result<Self, ChunkedUnevenCoreError>
```



## bevy_curve::cores::ChunkedUnevenCore::sample_interp

*Function*

Given a time `t`, obtain a [`InterpolationDatum`] which governs how interpolation might recover
a sample at time `t`. For example, when a [`Between`] value is returned, its contents can
be used to interpolate between the two contained values with the given parameter. The other
variants give additional context about where the value is relative to the family of samples.

[`Between`]: `InterpolationDatum::Between`

```rust
fn sample_interp(self: &Self, t: f32) -> InterpolationDatum<&[T]>
```



## bevy_curve::cores::ChunkedUnevenCore::width

*Function*

The sample width: the number of values that are contained in each sample.

```rust
fn width(self: &Self) -> usize
```



