**rand_distr > cauchy**

# Module: cauchy

## Contents

**Structs**

- [`Cauchy`](#cauchy) - The [Cauchy distribution](https://en.wikipedia.org/wiki/Cauchy_distribution) `Cauchy(x₀, γ)`.

**Enums**

- [`Error`](#error) - Error type returned from [`Cauchy::new`].

---

## rand_distr::cauchy::Cauchy

*Struct*

The [Cauchy distribution](https://en.wikipedia.org/wiki/Cauchy_distribution) `Cauchy(x₀, γ)`.

The Cauchy distribution is a continuous probability distribution with
parameters `x₀` (median) and `γ` (scale).
It describes the distribution of the ratio of two independent
normally distributed random variables with means `x₀` and scales `γ`.
In other words, if `X` and `Y` are independent normally distributed
random variables with means `x₀` and scales `γ`, respectively, then
`X / Y` is `Cauchy(x₀, γ)` distributed.

# Density function

`f(x) = 1 / (π * γ * (1 + ((x - x₀) / γ)²))`

# Plot

The plot illustrates the Cauchy distribution with various values of `x₀` and `γ`.
Note how the median parameter `x₀` shifts the distribution along the x-axis,
and how the scale `γ` changes the density around the median.

The standard Cauchy distribution is the special case with `x₀ = 0` and `γ = 1`,
which corresponds to the ratio of two [`StandardNormal`](crate::StandardNormal) distributions.

![Cauchy distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/cauchy.svg)

# Example

```
use rand_distr::{Cauchy, Distribution};

let cau = Cauchy::new(2.0, 5.0).unwrap();
let v = cau.sample(&mut rand::rng());
println!("{} is from a Cauchy(2, 5) distribution", v);
```

# Notes

Note that at least for `f32`, results are not fully portable due to minor
differences in the target system's *tan* implementation, `tanf`.

**Generic Parameters:**
- F

**Methods:**

- `fn new(median: F, scale: F) -> Result<Cauchy<F>, Error>` - Construct a new `Cauchy` with the given shape parameters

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



## rand_distr::cauchy::Error

*Enum*

Error type returned from [`Cauchy::new`].

**Variants:**
- `ScaleTooSmall` - `scale <= 0` or `nan`.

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



