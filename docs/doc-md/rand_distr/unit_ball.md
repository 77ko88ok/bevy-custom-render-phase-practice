**rand_distr > unit_ball**

# Module: unit_ball

## Contents

**Structs**

- [`UnitBall`](#unitball) - Samples uniformly from the volume of the unit ball in three dimensions.

---

## rand_distr::unit_ball::UnitBall

*Struct*

Samples uniformly from the volume of the unit ball in three dimensions.

Implemented via rejection sampling.

For a distribution that samples only from the surface of the unit ball,
see [`UnitSphere`](crate::UnitSphere).

For a similar distribution in two dimensions, see [`UnitDisc`](crate::UnitDisc).

# Plot

The following plot shows the unit ball in three dimensions.
This distribution samples individual points from the entire volume
of the ball.

![Unit ball](https://raw.githubusercontent.com/rust-random/charts/main/charts/unit_ball.svg)

# Example

```
use rand_distr::{UnitBall, Distribution};

let v: [f64; 3] = UnitBall.sample(&mut rand::rng());
println!("{:?} is from the unit ball.", v)
```

**Unit Struct**

**Traits:** Copy

**Trait Implementations:**

- **Distribution**
  - `fn sample<R>(self: &Self, rng: & mut R) -> [F; 3]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



