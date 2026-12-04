**rand_distr > poisson**

# Module: poisson

## Contents

**Structs**

- [`Poisson`](#poisson) - The [Poisson distribution](https://en.wikipedia.org/wiki/Poisson_distribution) `Poisson(λ)`.

**Enums**

- [`Error`](#error) - Error type returned from [`Poisson::new`].

---

## rand_distr::poisson::Error

*Enum*

Error type returned from [`Poisson::new`].

**Variants:**
- `ShapeTooSmall` - `lambda <= 0`
- `NonFinite` - `lambda = ∞` or `lambda = nan`
- `ShapeTooLarge` - `lambda` is too large, see [Poisson::MAX_LAMBDA]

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



## rand_distr::poisson::Poisson

*Struct*

The [Poisson distribution](https://en.wikipedia.org/wiki/Poisson_distribution) `Poisson(λ)`.

The Poisson distribution is a discrete probability distribution with
rate parameter `λ` (`lambda`). It models the number of events occurring in a fixed
interval of time or space.

This distribution has density function:
`f(k) = λ^k * exp(-λ) / k!` for `k >= 0`.

# Plot

The following plot shows the Poisson distribution with various values of `λ`.
Note how the expected number of events increases with `λ`.

![Poisson distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/poisson.svg)

# Example

```
use rand_distr::{Poisson, Distribution};

let poi = Poisson::new(2.0).unwrap();
let v: f64 = poi.sample(&mut rand::rng());
println!("{} is from a Poisson(2) distribution", v);
```

# Integer vs FP return type

This implementation uses floating-point (FP) logic internally.

Due to the parameter limit <code>λ < [Self::MAX_LAMBDA]</code>, it
statistically impossible to sample a value larger [`u64::MAX`]. As such, it
is reasonable to cast generated samples to `u64` using `as`:
`distr.sample(&mut rng) as u64` (and memory safe since Rust 1.45).
Similarly, when `λ < 4.2e9` it can be safely assumed that samples are less
than `u32::MAX`.

**Generic Parameters:**
- F

**Tuple Struct**: `()`

**Methods:**

- `fn new(lambda: F) -> Result<Poisson<F>, Error>` - Construct a new `Poisson` with the given shape parameter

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



