**rand_distr > weibull**

# Module: weibull

## Contents

**Structs**

- [`Weibull`](#weibull) - The [Weibull distribution](https://en.wikipedia.org/wiki/Weibull_distribution) `Weibull(λ, k)`.

**Enums**

- [`Error`](#error) - Error type returned from [`Weibull::new`].

---

## rand_distr::weibull::Error

*Enum*

Error type returned from [`Weibull::new`].

**Variants:**
- `ScaleTooSmall` - `scale <= 0` or `nan`.
- `ShapeTooSmall` - `shape <= 0` or `nan`.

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



## rand_distr::weibull::Weibull

*Struct*

The [Weibull distribution](https://en.wikipedia.org/wiki/Weibull_distribution) `Weibull(λ, k)`.

This is a family of continuous probability distributions with
scale parameter `λ` (`lambda`) and shape parameter `k`. It is used
to model reliability data, life data, and accelerated life testing data.

# Density function

`f(x; λ, k) = (k / λ) * (x / λ)^(k - 1) * exp(-(x / λ)^k)` for `x >= 0`.

# Plot

The following plot shows the Weibull distribution with various values of `λ` and `k`.

![Weibull distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/weibull.svg)

# Example
```
use rand::prelude::*;
use rand_distr::Weibull;

let val: f64 = rand::rng().sample(Weibull::new(1., 10.).unwrap());
println!("{}", val);
```

# Numerics

For small `k` like `< 0.005`, even with `f64` a significant number of samples will be so small that they underflow to `0.0`
or so big they overflow to `inf`. This is a limitation of the floating point representation and not specific to this implementation.

**Generic Parameters:**
- F

**Methods:**

- `fn new(scale: F, shape: F) -> Result<Weibull<F>, Error>` - Construct a new `Weibull` distribution with given `scale` and `shape`.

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



