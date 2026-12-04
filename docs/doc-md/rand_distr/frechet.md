**rand_distr > frechet**

# Module: frechet

## Contents

**Structs**

- [`Frechet`](#frechet) - The [Fréchet distribution](https://en.wikipedia.org/wiki/Fr%C3%A9chet_distribution) `Fréchet(α, μ, σ)`.

**Enums**

- [`Error`](#error) - Error type returned from [`Frechet::new`].

---

## rand_distr::frechet::Error

*Enum*

Error type returned from [`Frechet::new`].

**Variants:**
- `LocationNotFinite` - location is infinite or NaN
- `ScaleNotPositive` - scale is not finite positive number
- `ShapeNotPositive` - shape is not finite positive number

**Traits:** Copy, Eq, Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## rand_distr::frechet::Frechet

*Struct*

The [Fréchet distribution](https://en.wikipedia.org/wiki/Fr%C3%A9chet_distribution) `Fréchet(α, μ, σ)`.

The Fréchet distribution is a continuous probability distribution
with location parameter `μ` (`mu`), scale parameter `σ` (`sigma`),
and shape parameter `α` (`alpha`). It describes the distribution
of the maximum (or minimum) of a number of random variables.
It is also known as the Type II extreme value distribution.

# Density function

`f(x) = [(x - μ) / σ]^(-1 - α) exp[-(x - μ) / σ]^(-α) α / σ`

# Plot

The plot shows the Fréchet distribution with various values of `μ`, `σ`, and `α`.
Note how the location parameter `μ` shifts the distribution along the x-axis,
the scale parameter `σ` stretches or compresses the distribution along the x-axis,
and the shape parameter `α` changes the tail behavior.

![Fréchet distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/frechet.svg)

# Example

```
use rand::prelude::*;
use rand_distr::Frechet;

let val: f64 = rand::rng().sample(Frechet::new(0.0, 1.0, 1.0).unwrap());
println!("{}", val);
```

**Generic Parameters:**
- F

**Methods:**

- `fn new(location: F, scale: F, shape: F) -> Result<Frechet<F>, Error>` - Construct a new `Frechet` distribution with given `location`, `scale`, and `shape`.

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



