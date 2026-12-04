**rand_distr > fisher_f**

# Module: fisher_f

## Contents

**Structs**

- [`FisherF`](#fisherf) - The [Fisher F-distribution](https://en.wikipedia.org/wiki/F-distribution) `F(m, n)`.

**Enums**

- [`Error`](#error) - Error type returned from [`FisherF::new`].

---

## rand_distr::fisher_f::Error

*Enum*

Error type returned from [`FisherF::new`].

**Variants:**
- `MTooSmall` - `0.5 * m <= 0.0` or `nan`.
- `NTooSmall` - `0.5 * n <= 0.0` or `nan`.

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



## rand_distr::fisher_f::FisherF

*Struct*

The [Fisher F-distribution](https://en.wikipedia.org/wiki/F-distribution) `F(m, n)`.

This distribution is equivalent to the ratio of two normalised
chi-squared distributions, that is, `F(m,n) = (χ²(m)/m) /
(χ²(n)/n)`.

# Plot

The plot shows the F-distribution with various values of `m` and `n`.

![F-distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/fisher_f.svg)

# Example

```
use rand_distr::{FisherF, Distribution};

let f = FisherF::new(2.0, 32.0).unwrap();
let v = f.sample(&mut rand::rng());
println!("{} is from an F(2, 32) distribution", v)
```

**Generic Parameters:**
- F

**Methods:**

- `fn new(m: F, n: F) -> Result<FisherF<F>, Error>` - Create a new `FisherF` distribution, with the given parameter.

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



