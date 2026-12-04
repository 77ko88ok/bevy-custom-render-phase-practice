**rand_distr > chi_squared**

# Module: chi_squared

## Contents

**Structs**

- [`ChiSquared`](#chisquared) - The [chi-squared distribution](https://en.wikipedia.org/wiki/Chi-squared_distribution) `χ²(k)`.

**Enums**

- [`Error`](#error) - Error type returned from [`ChiSquared::new`] and [`StudentT::new`](crate::StudentT::new).

---

## rand_distr::chi_squared::ChiSquared

*Struct*

The [chi-squared distribution](https://en.wikipedia.org/wiki/Chi-squared_distribution) `χ²(k)`.

The chi-squared distribution is a continuous probability
distribution with parameter `k > 0` degrees of freedom.

For `k > 0` integral, this distribution is the sum of the squares
of `k` independent standard normal random variables. For other
`k`, this uses the equivalent characterisation
`χ²(k) = Gamma(k/2, 2)`.

# Plot

The plot shows the chi-squared distribution with various degrees
of freedom.

![Chi-squared distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/chi_squared.svg)

# Example

```
use rand_distr::{ChiSquared, Distribution};

let chi = ChiSquared::new(11.0).unwrap();
let v = chi.sample(&mut rand::rng());
println!("{} is from a χ²(11) distribution", v)
```

**Generic Parameters:**
- F

**Methods:**

- `fn new(k: F) -> Result<ChiSquared<F>, Error>` - Create a new chi-squared distribution with degrees-of-freedom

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



## rand_distr::chi_squared::Error

*Enum*

Error type returned from [`ChiSquared::new`] and [`StudentT::new`](crate::StudentT::new).

**Variants:**
- `DoFTooSmall` - `0.5 * k <= 0` or `nan`.

**Traits:** Error, Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



