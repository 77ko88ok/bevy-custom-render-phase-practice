**rand_distr > geometric**

# Module: geometric

## Contents

**Structs**

- [`Geometric`](#geometric) - The [geometric distribution](https://en.wikipedia.org/wiki/Geometric_distribution) `Geometric(p)`.
- [`StandardGeometric`](#standardgeometric) - The standard geometric distribution `Geometric(0.5)`.

**Enums**

- [`Error`](#error) - Error type returned from [`Geometric::new`].

---

## rand_distr::geometric::Error

*Enum*

Error type returned from [`Geometric::new`].

**Variants:**
- `InvalidProbability` - `p < 0 || p > 1` or `nan`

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



## rand_distr::geometric::Geometric

*Struct*

The [geometric distribution](https://en.wikipedia.org/wiki/Geometric_distribution) `Geometric(p)`.

This is the probability distribution of the number of failures
(bounded to `[0, u64::MAX]`) before the first success in a
series of [`Bernoulli`](crate::Bernoulli) trials, where the
probability of success on each trial is `p`.

This is the discrete analogue of the [exponential distribution](crate::Exp).

See [`StandardGeometric`](crate::StandardGeometric) for an optimised
implementation for `p = 0.5`.

# Density function

`f(k) = (1 - p)^k p` for `k >= 0`.

# Plot

The following plot illustrates the geometric distribution for various
values of `p`. Note how higher `p` values shift the distribution to
the left, and the mean of the distribution is `1/p`.

![Geometric distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/geometric.svg)

# Example
```
use rand_distr::{Geometric, Distribution};

let geo = Geometric::new(0.25).unwrap();
let v = geo.sample(&mut rand::rng());
println!("{} is from a Geometric(0.25) distribution", v);
```

**Methods:**

- `fn new(p: f64) -> Result<Self, Error>` - Construct a new `Geometric` distribution

**Traits:** Copy

**Trait Implementations:**

- **Distribution**
  - `fn sample<R>(self: &Self, rng: & mut R) -> u64`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## rand_distr::geometric::StandardGeometric

*Struct*

The standard geometric distribution `Geometric(0.5)`.

This is equivalent to `Geometric::new(0.5)`, but faster.

See [`Geometric`](crate::Geometric) for the general geometric distribution.

# Plot

The following plot illustrates the standard geometric distribution.

![Standard Geometric distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/standard_geometric.svg)

# Example
```
use rand::prelude::*;
use rand_distr::StandardGeometric;

let v = StandardGeometric.sample(&mut rand::rng());
println!("{} is from a Geometric(0.5) distribution", v);
```

# Notes
Implemented via iterated
[`Rng::gen::<u64>().leading_zeros()`](Rng::gen::<u64>().leading_zeros()).

**Unit Struct**

**Traits:** Copy

**Trait Implementations:**

- **Distribution**
  - `fn sample<R>(self: &Self, rng: & mut R) -> u64`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



