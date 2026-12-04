**rand_distr > unit_disc**

# Module: unit_disc

## Contents

**Structs**

- [`UnitDisc`](#unitdisc) - Samples uniformly from the unit disc in two dimensions.

---

## rand_distr::unit_disc::UnitDisc

*Struct*

Samples uniformly from the unit disc in two dimensions.

Implemented via rejection sampling.

For a distribution that samples only from the circumference of the unit disc,
see [`UnitCircle`](crate::UnitCircle).

For a similar distribution in three dimensions, see [`UnitBall`](crate::UnitBall).

# Plot

The following plot shows the unit disc.
This distribution samples individual points from the entire area of the disc.

![Unit disc](https://raw.githubusercontent.com/rust-random/charts/main/charts/unit_disc.svg)

# Example

```
use rand_distr::{UnitDisc, Distribution};

let v: [f64; 2] = UnitDisc.sample(&mut rand::rng());
println!("{:?} is from the unit Disc.", v)
```

**Unit Struct**

**Traits:** Copy

**Trait Implementations:**

- **Distribution**
  - `fn sample<R>(self: &Self, rng: & mut R) -> [F; 2]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



