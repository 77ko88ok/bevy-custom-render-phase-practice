**rand_distr > unit_circle**

# Module: unit_circle

## Contents

**Structs**

- [`UnitCircle`](#unitcircle) - Samples uniformly from the circumference of the unit circle in two dimensions.

---

## rand_distr::unit_circle::UnitCircle

*Struct*

Samples uniformly from the circumference of the unit circle in two dimensions.

Implemented via a method by von Neumann[^1].

For a distribution that also samples from the interior of the unit circle,
see [`UnitDisc`](crate::UnitDisc).

For a similar distribution in three dimensions, see [`UnitSphere`](crate::UnitSphere).

# Plot

The following plot shows the unit circle.

![Unit circle](https://raw.githubusercontent.com/rust-random/charts/main/charts/unit_circle.svg)

# Example

```
use rand_distr::{UnitCircle, Distribution};

let v: [f64; 2] = UnitCircle.sample(&mut rand::rng());
println!("{:?} is from the unit circle.", v)
```

[^1]: von Neumann, J. (1951) [*Various Techniques Used in Connection with
      Random Digits.*](https://mcnp.lanl.gov/pdf_files/nbs_vonneumann.pdf)
      NBS Appl. Math. Ser., No. 12. Washington, DC: U.S. Government Printing
      Office, pp. 36-38.

**Unit Struct**

**Traits:** Copy

**Trait Implementations:**

- **Distribution**
  - `fn sample<R>(self: &Self, rng: & mut R) -> [F; 2]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



