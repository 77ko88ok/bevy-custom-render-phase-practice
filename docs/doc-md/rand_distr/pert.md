**rand_distr > pert**

# Module: pert

## Contents

**Structs**

- [`Pert`](#pert) - The [PERT distribution](https://en.wikipedia.org/wiki/PERT_distribution) `PERT(min, max, mode, shape)`.
- [`PertBuilder`](#pertbuilder) - Struct used to build a [`Pert`]

**Enums**

- [`PertError`](#perterror) - Error type returned from [`Pert`] constructors.

---

## rand_distr::pert::Pert

*Struct*

The [PERT distribution](https://en.wikipedia.org/wiki/PERT_distribution) `PERT(min, max, mode, shape)`.

Similar to the [`Triangular`] distribution, the PERT distribution is
parameterised by a range and a mode within that range. Unlike the
[`Triangular`] distribution, the probability density function of the PERT
distribution is smooth, with a configurable weighting around the mode.

# Plot

The following plot shows the PERT distribution with `min = -1`, `max = 1`,
and various values of `mode` and `shape`.

![PERT distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/pert.svg)

# Example

```rust
use rand_distr::{Pert, Distribution};

let d = Pert::new(0., 5.).with_mode(2.5).unwrap();
let v = d.sample(&mut rand::rng());
println!("{} is from a PERT distribution", v);
```

[`Triangular`]: crate::Triangular

**Generic Parameters:**
- F

**Methods:**

- `fn new(min: F, max: F) -> PertBuilder<F>` - Construct a PERT distribution with defined `min`, `max`

**Traits:** Copy

**Trait Implementations:**

- **Distribution**
  - `fn sample<R>(self: &Self, rng: & mut R) -> F`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## rand_distr::pert::PertBuilder

*Struct*

Struct used to build a [`Pert`]

**Generic Parameters:**
- F

**Methods:**

- `fn with_shape(self: Self, shape: F) -> PertBuilder<F>` - Set the shape parameter
- `fn with_mean(self: Self, mean: F) -> Result<Pert<F>, PertError>` - Specify the mean
- `fn with_mode(self: Self, mode: F) -> Result<Pert<F>, PertError>` - Specify the mode

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## rand_distr::pert::PertError

*Enum*

Error type returned from [`Pert`] constructors.

**Variants:**
- `RangeTooSmall` - `max < min` or `min` or `max` is NaN.
- `ModeRange` - `mode < min` or `mode > max` or `mode` is NaN.
- `ShapeTooSmall` - `shape < 0` or `shape` is NaN

**Traits:** Eq, Error, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



