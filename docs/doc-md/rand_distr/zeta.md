**rand_distr > zeta**

# Module: zeta

## Contents

**Structs**

- [`Zeta`](#zeta) - The [Zeta distribution](https://en.wikipedia.org/wiki/Zeta_distribution) `Zeta(s)`.

**Enums**

- [`Error`](#error) - Error type returned from [`Zeta::new`].

---

## rand_distr::zeta::Error

*Enum*

Error type returned from [`Zeta::new`].

**Variants:**
- `STooSmall` - `s <= 1` or `nan`.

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



## rand_distr::zeta::Zeta

*Struct*

The [Zeta distribution](https://en.wikipedia.org/wiki/Zeta_distribution) `Zeta(s)`.

The [Zeta distribution](https://en.wikipedia.org/wiki/Zeta_distribution)
is a discrete probability distribution with parameter `s`.
It is a special case of the [`Zipf`](crate::Zipf) distribution with `n = ∞`.
It is also known as the discrete Pareto, Riemann-Zeta, Zipf, or Zipf–Estoup distribution.

# Density function

`f(k) = k^(-s) / ζ(s)` for `k >= 1`, where `ζ` is the
[Riemann zeta function](https://en.wikipedia.org/wiki/Riemann_zeta_function).

# Plot

The following plot illustrates the zeta distribution for various values of `s`.

![Zeta distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/zeta.svg)

# Example
```
use rand::prelude::*;
use rand_distr::Zeta;

let val: f64 = rand::rng().sample(Zeta::new(1.5).unwrap());
println!("{}", val);
```

# Integer vs FP return type

This implementation uses floating-point (FP) logic internally, which can
potentially generate very large samples (exceeding e.g. `u64::MAX`).

It is *safe* to cast such results to an integer type using `as`
(e.g. `distr.sample(&mut rng) as u64`), since such casts are saturating
(e.g. `2f64.powi(64) as u64 == u64::MAX`). It is up to the user to
determine whether this potential loss of accuracy is acceptable
(this determination may depend on the distribution's parameters).

# Notes

The zeta distribution has no upper limit. Sampled values may be infinite.
In particular, a value of infinity might be returned for the following
reasons:
1. it is the best representation in the type `F` of the actual sample.
2. to prevent infinite loops for very small `s`.

# Implementation details

We are using the algorithm from
[Non-Uniform Random Variate Generation](https://doi.org/10.1007/978-1-4613-8643-8),
Section 6.1, page 551.

**Generic Parameters:**
- F

**Methods:**

- `fn new(s: F) -> Result<Zeta<F>, Error>` - Construct a new `Zeta` distribution with given `s` parameter.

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



