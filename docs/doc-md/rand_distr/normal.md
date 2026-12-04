**rand_distr > normal**

# Module: normal

## Contents

**Structs**

- [`LogNormal`](#lognormal) - The [log-normal distribution](https://en.wikipedia.org/wiki/Log-normal_distribution) `ln N(μ, σ²)`.
- [`Normal`](#normal) - The [Normal distribution](https://en.wikipedia.org/wiki/Normal_distribution) `N(μ, σ²)`.
- [`StandardNormal`](#standardnormal) - The standard Normal distribution `N(0, 1)`.

**Enums**

- [`Error`](#error) - Error type returned from [`Normal::new`] and [`LogNormal::new`](crate::LogNormal::new).

---

## rand_distr::normal::Error

*Enum*

Error type returned from [`Normal::new`] and [`LogNormal::new`](crate::LogNormal::new).

**Variants:**
- `MeanTooSmall` - The mean value is too small (log-normal samples must be positive)
- `BadVariance` - The standard deviation or other dispersion parameter is not finite.

**Traits:** Copy, Eq, Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## rand_distr::normal::LogNormal

*Struct*

The [log-normal distribution](https://en.wikipedia.org/wiki/Log-normal_distribution) `ln N(μ, σ²)`.

This is the distribution of the random variable `X = exp(Y)` where `Y` is
normally distributed with mean `μ` and variance `σ²`. In other words, if
`X` is log-normal distributed, then `ln(X)` is `N(μ, σ²)` distributed.

# Plot

The following diagram shows the log-normal distribution with various values
of `μ` and `σ`.

![Log-normal distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/log_normal.svg)

# Example

```
use rand_distr::{LogNormal, Distribution};

// mean 2, standard deviation 3
let log_normal = LogNormal::new(2.0, 3.0).unwrap();
let v = log_normal.sample(&mut rand::rng());
println!("{} is from an ln N(2, 9) distribution", v)
```

**Generic Parameters:**
- F

**Methods:**

- `fn new(mu: F, sigma: F) -> Result<LogNormal<F>, Error>` - Construct, from (log-space) mean and standard deviation
- `fn from_mean_cv(mean: F, cv: F) -> Result<LogNormal<F>, Error>` - Construct, from (linear-space) mean and coefficient of variation
- `fn from_zscore(self: &Self, zscore: F) -> F` - Sample from a z-score

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Distribution**
  - `fn sample<R>(self: &Self, rng: & mut R) -> F`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## rand_distr::normal::Normal

*Struct*

The [Normal distribution](https://en.wikipedia.org/wiki/Normal_distribution) `N(μ, σ²)`.

The Normal distribution, also known as the Gaussian distribution or
bell curve, is a continuous probability distribution with mean
`μ` (`mu`) and standard deviation `σ` (`sigma`).
It is used to model continuous data that tend to cluster around a mean.
The Normal distribution is symmetric and characterized by its bell-shaped curve.

See [`StandardNormal`](crate::StandardNormal) for an
optimised implementation for `μ = 0` and `σ = 1`.

# Density function

`f(x) = (1 / sqrt(2π σ²)) * exp(-((x - μ)² / (2σ²)))`

# Plot

The following diagram shows the Normal distribution with various values of `μ`
and `σ`.
The blue curve is the [`StandardNormal`](crate::StandardNormal) distribution, `N(0, 1)`.

![Normal distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/normal.svg)

# Example

```
use rand_distr::{Normal, Distribution};

// mean 2, standard deviation 3
let normal = Normal::new(2.0, 3.0).unwrap();
let v = normal.sample(&mut rand::rng());
println!("{} is from a N(2, 9) distribution", v)
```

# Notes

Implemented via the ZIGNOR variant[^1] of the Ziggurat method.

[^1]: Jurgen A. Doornik (2005). [*An Improved Ziggurat Method to
      Generate Normal Random Samples*](
      https://www.doornik.com/research/ziggurat.pdf).
      Nuffield College, Oxford

**Generic Parameters:**
- F

**Methods:**

- `fn new(mean: F, std_dev: F) -> Result<Normal<F>, Error>` - Construct, from mean and standard deviation
- `fn from_mean_cv(mean: F, cv: F) -> Result<Normal<F>, Error>` - Construct, from mean and coefficient of variation
- `fn from_zscore(self: &Self, zscore: F) -> F` - Sample from a z-score
- `fn mean(self: &Self) -> F` - Returns the mean (`μ`) of the distribution.
- `fn std_dev(self: &Self) -> F` - Returns the standard deviation (`σ`) of the distribution.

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



## rand_distr::normal::StandardNormal

*Struct*

The standard Normal distribution `N(0, 1)`.

This is equivalent to `Normal::new(0.0, 1.0)`, but faster.

See [`Normal`](crate::Normal) for the general Normal distribution.

# Plot

The following diagram shows the standard Normal distribution.

![Standard Normal distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/standard_normal.svg)

# Example
```
use rand::prelude::*;
use rand_distr::StandardNormal;

let val: f64 = rand::rng().sample(StandardNormal);
println!("{}", val);
```

# Notes

Implemented via the ZIGNOR variant[^1] of the Ziggurat method.

[^1]: Jurgen A. Doornik (2005). [*An Improved Ziggurat Method to
      Generate Normal Random Samples*](
      https://www.doornik.com/research/ziggurat.pdf).
      Nuffield College, Oxford

**Unit Struct**

**Traits:** Copy

**Trait Implementations:**

- **Distribution**
  - `fn sample<R>(self: &Self, rng: & mut R) -> f64`
- **Distribution**
  - `fn sample<R>(self: &Self, rng: & mut R) -> f32`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



