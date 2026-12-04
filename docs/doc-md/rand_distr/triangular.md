**rand_distr > triangular**

# Module: triangular

## Contents

**Structs**

- [`Triangular`](#triangular) - The [triangular distribution](https://en.wikipedia.org/wiki/Triangular_distribution) `Triangular(min, max, mode)`.

**Enums**

- [`TriangularError`](#triangularerror) - Error type returned from [`Triangular::new`].

---

## rand_distr::triangular::Triangular

*Struct*

The [triangular distribution](https://en.wikipedia.org/wiki/Triangular_distribution) `Triangular(min, max, mode)`.

A continuous probability distribution parameterised by a range, and a mode
(most likely value) within that range.

The probability density function is triangular. For a similar distribution
with a smooth PDF, see the [`Pert`] distribution.

# Plot

The following plot shows the triangular distribution with various values of
`min`, `max`, and `mode`.

![Triangular distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/triangular.svg)

# Example

```rust
use rand_distr::{Triangular, Distribution};

let d = Triangular::new(0., 5., 2.5).unwrap();
let v = d.sample(&mut rand::rng());
println!("{} is from a triangular distribution", v);
```

[`Pert`]: crate::Pert

**Generic Parameters:**
- F

**Methods:**

- `fn new(min: F, max: F, mode: F) -> Result<Triangular<F>, TriangularError>` - Set up the Triangular distribution with defined `min`, `max` and `mode`.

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



## rand_distr::triangular::TriangularError

*Enum*

Error type returned from [`Triangular::new`].

**Variants:**
- `RangeTooSmall` - `max < min` or `min` or `max` is NaN.
- `ModeRange` - `mode < min` or `mode > max` or `mode` is NaN.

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



