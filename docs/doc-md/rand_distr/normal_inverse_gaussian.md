**rand_distr > normal_inverse_gaussian**

# Module: normal_inverse_gaussian

## Contents

**Structs**

- [`NormalInverseGaussian`](#normalinversegaussian) - The [normal-inverse Gaussian distribution](https://en.wikipedia.org/wiki/Normal-inverse_Gaussian_distribution) `NIG(α, β)`.

**Enums**

- [`Error`](#error) - Error type returned from [`NormalInverseGaussian::new`]

---

## rand_distr::normal_inverse_gaussian::Error

*Enum*

Error type returned from [`NormalInverseGaussian::new`]

**Variants:**
- `AlphaNegativeOrNull` - `alpha <= 0` or `nan`.
- `AlphaInfinite` - `alpha` is `inf` (or, if subnormals are disabled, too close to the maximum finite float value)
- `AbsoluteBetaNotLessThanAlpha` - `|beta| >= alpha` or `nan`.

**Traits:** Eq, Error, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## rand_distr::normal_inverse_gaussian::NormalInverseGaussian

*Struct*

The [normal-inverse Gaussian distribution](https://en.wikipedia.org/wiki/Normal-inverse_Gaussian_distribution) `NIG(α, β)`.

This is a continuous probability distribution with two parameters,
`α` (`alpha`) and `β` (`beta`), defined in `(-∞, ∞)`.
It is also known as the normal-Wald distribution.

# Plot

The following plot shows the normal-inverse Gaussian distribution with various values of `α` and `β`.

![Normal-inverse Gaussian distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/normal_inverse_gaussian.svg)

# Example
```
use rand_distr::{NormalInverseGaussian, Distribution};

let norm_inv_gauss = NormalInverseGaussian::new(2.0, 1.0).unwrap();
let v = norm_inv_gauss.sample(&mut rand::rng());
println!("{} is from a normal-inverse Gaussian(2, 1) distribution", v);
```

**Generic Parameters:**
- F

**Methods:**

- `fn new(alpha: F, beta: F) -> Result<NormalInverseGaussian<F>, Error>` - Construct a new `NormalInverseGaussian` distribution with the given alpha (tail heaviness) and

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



