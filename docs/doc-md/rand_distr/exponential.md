**rand_distr > exponential**

# Module: exponential

## Contents

**Structs**

- [`Exp`](#exp) - The [exponential distribution](https://en.wikipedia.org/wiki/Exponential_distribution) `Exp(λ)`.
- [`Exp1`](#exp1) - The standard exponential distribution `Exp(1)`.

**Enums**

- [`Error`](#error) - Error type returned from [`Exp::new`].

---

## rand_distr::exponential::Error

*Enum*

Error type returned from [`Exp::new`].

**Variants:**
- `LambdaTooSmall` - `lambda < 0` or is `-0.0` is `nan`.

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



## rand_distr::exponential::Exp

*Struct*

The [exponential distribution](https://en.wikipedia.org/wiki/Exponential_distribution) `Exp(λ)`.

The exponential distribution is a continuous probability distribution
with rate parameter `λ` (`lambda`). It describes the time between events
in a [`Poisson`](crate::Poisson) process, i.e. a process in which
events occur continuously and independently at a constant average rate.

See [`Exp1`](crate::Exp1) for an optimised implementation for `λ = 1`.

# Density function

`f(x) = λ * exp(-λ * x)` for `x > 0`, when `λ > 0`.

For `λ = 0`, all samples yield infinity (because a Poisson process
with rate 0 has no events).

# Plot

The following plot illustrates the exponential distribution with
various values of `λ`.
The `λ` parameter controls the rate of decay as `x` approaches infinity,
and the mean of the distribution is `1/λ`.

![Exponential distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/exponential.svg)

# Example

```
use rand_distr::{Exp, Distribution};

let exp = Exp::new(2.0).unwrap();
let v = exp.sample(&mut rand::rng());
println!("{} is from a Exp(2) distribution", v);
```

**Generic Parameters:**
- F

**Methods:**

- `fn new(lambda: F) -> Result<Exp<F>, Error>` - Construct a new `Exp` with the given shape parameter

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Distribution**
  - `fn sample<R>(self: &Self, rng: & mut R) -> F`



## rand_distr::exponential::Exp1

*Struct*

The standard exponential distribution `Exp(1)`.

This is equivalent to `Exp::new(1.0)` or sampling with
`-rng.gen::<f64>().ln()`, but faster.

See [`Exp`](crate::Exp) for the general exponential distribution.

# Plot

The following plot illustrates the exponential distribution with `λ = 1`.

![Exponential distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/exponential_exp1.svg)

# Example

```
use rand::prelude::*;
use rand_distr::Exp1;

let val: f64 = rand::rng().sample(Exp1);
println!("{}", val);
```

# Notes

Implemented via the ZIGNOR variant[^1] of the Ziggurat method. The exact
description in the paper was adjusted to use tables for the exponential
distribution rather than normal.

[^1]: Jurgen A. Doornik (2005). [*An Improved Ziggurat Method to
      Generate Normal Random Samples*](
      https://www.doornik.com/research/ziggurat.pdf).
      Nuffield College, Oxford

**Unit Struct**

**Traits:** Copy

**Trait Implementations:**

- **Distribution**
  - `fn sample<R>(self: &Self, rng: & mut R) -> f32`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Distribution**
  - `fn sample<R>(self: &Self, rng: & mut R) -> f64`



