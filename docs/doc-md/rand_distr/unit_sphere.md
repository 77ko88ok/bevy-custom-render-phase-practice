**rand_distr > unit_sphere**

# Module: unit_sphere

## Contents

**Structs**

- [`UnitSphere`](#unitsphere) - Samples uniformly from the surface of the unit sphere in three dimensions.

---

## rand_distr::unit_sphere::UnitSphere

*Struct*

Samples uniformly from the surface of the unit sphere in three dimensions.

Implemented via a method by Marsaglia[^1].

For a distribution that also samples from the interior of the sphere,
see [`UnitBall`](crate::UnitBall).

For a similar distribution in two dimensions, see [`UnitCircle`](crate::UnitCircle).

# Plot

The following plot shows the unit sphere as a wireframe.
The wireframe is meant to illustrate that this distribution samples
from the surface of the sphere only, not from the interior.

![Unit sphere](https://raw.githubusercontent.com/rust-random/charts/main/charts/unit_sphere.svg)

# Example

```
use rand_distr::{UnitSphere, Distribution};

let v: [f64; 3] = UnitSphere.sample(&mut rand::rng());
println!("{:?} is from the unit sphere surface.", v)
```

[^1]: Marsaglia, George (1972). [*Choosing a Point from the Surface of a
      Sphere.*](https://doi.org/10.1214/aoms/1177692644)
      Ann. Math. Statist. 43, no. 2, 645--646.

**Unit Struct**

**Traits:** Copy

**Trait Implementations:**

- **Distribution**
  - `fn sample<R>(self: &Self, rng: & mut R) -> [F; 3]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



