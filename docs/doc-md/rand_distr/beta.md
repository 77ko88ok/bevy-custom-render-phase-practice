**rand_distr > beta**

# Module: beta

## Contents

**Structs**

- [`Beta`](#beta) - The [Beta distribution](https://en.wikipedia.org/wiki/Beta_distribution) `Beta(α, β)`.

**Enums**

- [`Error`](#error) - Error type returned from [`Beta::new`].

---

## rand_distr::beta::Beta

*Struct*

The [Beta distribution](https://en.wikipedia.org/wiki/Beta_distribution) `Beta(α, β)`.

The Beta distribution is a continuous probability distribution
defined on the interval `[0, 1]`. It is the conjugate prior for the
parameter `p` of the [`Binomial`][crate::Binomial] distribution.

It has two shape parameters `α` (alpha) and `β` (beta) which control
the shape of the distribution. Both `a` and `β` must be greater than zero.
The distribution is symmetric when `α = β`.

# Plot

The plot shows the Beta distribution with various combinations
of `α` and `β`.

![Beta distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/beta.svg)

# Example

```
use rand_distr::{Distribution, Beta};

let beta = Beta::new(2.0, 5.0).unwrap();
let v = beta.sample(&mut rand::rng());
println!("{} is from a Beta(2, 5) distribution", v);
```

**Generic Parameters:**
- F

**Methods:**

- `fn new(alpha: F, beta: F) -> Result<Beta<F>, Error>` - Construct an object representing the `Beta(alpha, beta)`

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



## rand_distr::beta::Error

*Enum*

Error type returned from [`Beta::new`].

**Variants:**
- `AlphaTooSmall` - `alpha <= 0` or `nan`.
- `BetaTooSmall` - `beta <= 0` or `nan`.

**Traits:** Eq, Error, Copy

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



