**rand_distr > pareto**

# Module: pareto

## Contents

**Structs**

- [`Pareto`](#pareto) - The [Pareto distribution](https://en.wikipedia.org/wiki/Pareto_distribution) `Pareto(xₘ, α)`.

**Enums**

- [`Error`](#error) - Error type returned from [`Pareto::new`].

---

## rand_distr::pareto::Error

*Enum*

Error type returned from [`Pareto::new`].

**Variants:**
- `ScaleTooSmall` - `scale <= 0` or `nan`.
- `ShapeTooSmall` - `shape <= 0` or `nan`.

**Traits:** Copy, Eq, Error

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## rand_distr::pareto::Pareto

*Struct*

The [Pareto distribution](https://en.wikipedia.org/wiki/Pareto_distribution) `Pareto(xₘ, α)`.

The Pareto distribution is a continuous probability distribution with
scale parameter `xₘ` ( or `k`) and shape parameter `α`.

# Plot

The following plot shows the Pareto distribution with various values of
`xₘ` and `α`.
Note how the shape parameter `α` corresponds to the height of the jump
in density at `x = xₘ`, and to the rate of decay in the tail.

![Pareto distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/pareto.svg)

# Example
```
use rand::prelude::*;
use rand_distr::Pareto;

let val: f64 = rand::rng().sample(Pareto::new(1., 2.).unwrap());
println!("{}", val);
```

**Generic Parameters:**
- F

**Methods:**

- `fn new(scale: F, shape: F) -> Result<Pareto<F>, Error>` - Construct a new Pareto distribution with given `scale` and `shape`.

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



