**rand_distr > zipf**

# Module: zipf

## Contents

**Structs**

- [`Zipf`](#zipf) - The Zipf (Zipfian) distribution `Zipf(n, s)`.

**Enums**

- [`Error`](#error) - Error type returned from [`Zipf::new`].

---

## rand_distr::zipf::Error

*Enum*

Error type returned from [`Zipf::new`].

**Variants:**
- `STooSmall` - `s < 0` or `s` is `nan`
- `NTooSmall` - `n < 1` or `n` is `nan`
- `IllDefined` - `n = inf` and `s <= 1`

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



## rand_distr::zipf::Zipf

*Struct*

The Zipf (Zipfian) distribution `Zipf(n, s)`.

The samples follow [Zipf's law](https://en.wikipedia.org/wiki/Zipf%27s_law):
The frequency of each sample from a finite set of size `n` is inversely
proportional to a power of its frequency rank (with exponent `s`).

For large `n`, this converges to the [`Zeta`](crate::Zeta) distribution.

For `s = 0`, this becomes a [`uniform`](crate::Uniform) distribution.

# Plot

The following plot illustrates the Zipf distribution for `n = 10` and
various values of `s`.

![Zipf distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/zipf.svg)

# Example
```
use rand::prelude::*;
use rand_distr::Zipf;

let val: f64 = rand::rng().sample(Zipf::new(10.0, 1.5).unwrap());
println!("{}", val);
```

# Integer vs FP return type

This implementation uses floating-point (FP) logic internally. It may be
expected that the samples are no greater than `n`, thus it is reasonable to
cast generated samples to any integer type which can also represent `n`
(e.g. `distr.sample(&mut rng) as u64`).

# Implementation details

Implemented via [rejection sampling](https://en.wikipedia.org/wiki/Rejection_sampling),
due to Jason Crease[1].

[1]: https://jasoncrease.medium.com/rejection-sampling-the-zipf-distribution-6b359792cffa

**Generic Parameters:**
- F

**Methods:**

- `fn new(n: F, s: F) -> Result<Zipf<F>, Error>` - Construct a new `Zipf` distribution for a set with `n` elements and a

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



