**rand_distr > gumbel**

# Module: gumbel

## Contents

**Structs**

- [`Gumbel`](#gumbel) - The [Gumbel distribution](https://en.wikipedia.org/wiki/Gumbel_distribution) `Gumbel(μ, β)`.

**Enums**

- [`Error`](#error) - Error type returned from [`Gumbel::new`].

---

## rand_distr::gumbel::Error

*Enum*

Error type returned from [`Gumbel::new`].

**Variants:**
- `LocationNotFinite` - location is infinite or NaN
- `ScaleNotPositive` - scale is not finite positive number

**Traits:** Copy, Eq, Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## rand_distr::gumbel::Gumbel

*Struct*

The [Gumbel distribution](https://en.wikipedia.org/wiki/Gumbel_distribution) `Gumbel(μ, β)`.

The Gumbel distribution is a continuous probability distribution
with location parameter `μ` (`mu`) and scale parameter `β` (`beta`).
It is used to model the distribution of the maximum (or minimum)
of a number of samples of various distributions.

# Density function

`f(x) = exp(-(z + exp(-z))) / β`, where `z = (x - μ) / β`.

# Plot

The following plot illustrates the Gumbel distribution with various values of `μ` and `β`.
Note how the location parameter `μ` shifts the distribution along the x-axis,
and the scale parameter `β` changes the density around `μ`.
Note also the asymptotic behavior of the distribution towards the right.

![Gumbel distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/gumbel.svg)

# Example
```
use rand::prelude::*;
use rand_distr::Gumbel;

let val: f64 = rand::rng().sample(Gumbel::new(0.0, 1.0).unwrap());
println!("{}", val);
```

**Generic Parameters:**
- F

**Methods:**

- `fn new(location: F, scale: F) -> Result<Gumbel<F>, Error>` - Construct a new `Gumbel` distribution with given `location` and `scale`.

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



