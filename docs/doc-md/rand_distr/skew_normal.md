**rand_distr > skew_normal**

# Module: skew_normal

## Contents

**Structs**

- [`SkewNormal`](#skewnormal) - The [skew normal distribution](https://en.wikipedia.org/wiki/Skew_normal_distribution) `SN(ξ, ω, α)`.

**Enums**

- [`Error`](#error) - Error type returned from [`SkewNormal::new`].

---

## rand_distr::skew_normal::Error

*Enum*

Error type returned from [`SkewNormal::new`].

**Variants:**
- `ScaleTooSmall` - The scale parameter is not finite or it is less or equal to zero.
- `BadShape` - The shape parameter is not finite.

**Traits:** Copy, Eq, Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## rand_distr::skew_normal::SkewNormal

*Struct*

The [skew normal distribution](https://en.wikipedia.org/wiki/Skew_normal_distribution) `SN(ξ, ω, α)`.

The skew normal distribution is a generalization of the
[`Normal`](crate::Normal) distribution to allow for non-zero skewness.
It has location parameter `ξ` (`xi`), scale parameter `ω` (`omega`),
and shape parameter `α` (`alpha`).

The `ξ` and `ω` parameters correspond to the mean `μ` and standard
deviation `σ` of the normal distribution, respectively.
The `α` parameter controls the skewness.

# Density function

It has the density function, for `scale > 0`,
`f(x) = 2 / scale * phi((x - location) / scale) * Phi(alpha * (x - location) / scale)`
where `phi` and `Phi` are the density and distribution of a standard normal variable.

# Plot

The following plot shows the skew normal distribution with `location = 0`, `scale = 1`
(corresponding to the [`standard normal distribution`](crate::StandardNormal)), and
various values of `shape`.

![Skew normal distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/skew_normal.svg)

# Example

```
use rand_distr::{SkewNormal, Distribution};

// location 2, scale 3, shape 1
let skew_normal = SkewNormal::new(2.0, 3.0, 1.0).unwrap();
let v = skew_normal.sample(&mut rand::rng());
println!("{} is from a SN(2, 3, 1) distribution", v)
```

# Implementation details

We are using the algorithm from [A Method to Simulate the Skew Normal Distribution].

[skew normal distribution]: https://en.wikipedia.org/wiki/Skew_normal_distribution
[`Normal`]: struct.Normal.html
[A Method to Simulate the Skew Normal Distribution]: https://dx.doi.org/10.4236/am.2014.513201

**Generic Parameters:**
- F

**Methods:**

- `fn new(location: F, scale: F, shape: F) -> Result<SkewNormal<F>, Error>` - Construct, from location, scale and shape.
- `fn location(self: &Self) -> F` - Returns the location of the distribution.
- `fn scale(self: &Self) -> F` - Returns the scale of the distribution.
- `fn shape(self: &Self) -> F` - Returns the shape of the distribution.

**Traits:** Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Distribution**
  - `fn sample<R>(self: &Self, rng: & mut R) -> F`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



