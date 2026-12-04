**rand_distr > inverse_gaussian**

# Module: inverse_gaussian

## Contents

**Structs**

- [`InverseGaussian`](#inversegaussian) - The [inverse Gaussian distribution](https://en.wikipedia.org/wiki/Inverse_Gaussian_distribution) `IG(μ, λ)`.

**Enums**

- [`Error`](#error) - Error type returned from [`InverseGaussian::new`]

---

## rand_distr::inverse_gaussian::Error

*Enum*

Error type returned from [`InverseGaussian::new`]

**Variants:**
- `MeanNegativeOrNull` - `mean <= 0` or `nan`.
- `ShapeNegativeOrNull` - `shape <= 0` or `nan`.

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



## rand_distr::inverse_gaussian::InverseGaussian

*Struct*

The [inverse Gaussian distribution](https://en.wikipedia.org/wiki/Inverse_Gaussian_distribution) `IG(μ, λ)`.

This is a continuous probability distribution with mean parameter `μ` (`mu`)
and shape parameter `λ` (`lambda`), defined for `x > 0`.
It is also known as the Wald distribution.

# Plot

The following plot shows the inverse Gaussian distribution
with various values of `μ` and `λ`.

![Inverse Gaussian distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/inverse_gaussian.svg)

# Example
```
use rand_distr::{InverseGaussian, Distribution};

let inv_gauss = InverseGaussian::new(1.0, 2.0).unwrap();
let v = inv_gauss.sample(&mut rand::rng());
println!("{} is from a inverse Gaussian(1, 2) distribution", v);
```

**Generic Parameters:**
- F

**Methods:**

- `fn new(mean: F, shape: F) -> Result<InverseGaussian<F>, Error>` - Construct a new `InverseGaussian` distribution with the given mean and

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Distribution**
  - `fn sample<R>(self: &Self, rng: & mut R) -> F`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



