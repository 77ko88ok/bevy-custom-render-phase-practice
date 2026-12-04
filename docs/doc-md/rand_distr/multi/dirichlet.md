**rand_distr > multi > dirichlet**

# Module: multi::dirichlet

## Contents

**Structs**

- [`Dirichlet`](#dirichlet) - The [Dirichlet distribution](https://en.wikipedia.org/wiki/Dirichlet_distribution) `Dirichlet(α₁, α₂, ..., αₖ)`.

**Enums**

- [`Error`](#error) - Error type returned from [`Dirichlet::new`].

---

## rand_distr::multi::dirichlet::Dirichlet

*Struct*

The [Dirichlet distribution](https://en.wikipedia.org/wiki/Dirichlet_distribution) `Dirichlet(α₁, α₂, ..., αₖ)`.

The Dirichlet distribution is a family of continuous multivariate
probability distributions parameterized by a vector of positive
real numbers `α₁, α₂, ..., αₖ`, where `k` is the number of dimensions
of the distribution. The distribution is supported on the `k-1`-dimensional
simplex, which is the set of points `x = [x₁, x₂, ..., xₖ]` such that
`0 ≤ xᵢ ≤ 1` and `∑ xᵢ = 1`.
It is a multivariate generalization of the [`Beta`](crate::Beta) distribution.
The distribution is symmetric when all `αᵢ` are equal.

# Plot

The following plot illustrates the 2-dimensional simplices for various
3-dimensional Dirichlet distributions.

![Dirichlet distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/dirichlet.png)

# Example

```
use rand::prelude::*;
use rand_distr::multi::Dirichlet;
use rand_distr::multi::MultiDistribution;

let dirichlet = Dirichlet::new(&[1.0, 2.0, 3.0]).unwrap();
let samples = dirichlet.sample(&mut rand::rng());
println!("{:?} is from a Dirichlet(&[1.0, 2.0, 3.0]) distribution", samples);
```

**Generic Parameters:**
- F

**Methods:**

- `fn new(alpha: &[F]) -> Result<Dirichlet<F>, Error>` - Construct a new `Dirichlet` with the given alpha parameter `alpha`.

**Trait Implementations:**

- **Distribution**
  - `fn sample<R>(self: &Self, rng: & mut R) -> Vec<F>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MultiDistribution**
  - `fn sample_len(self: &Self) -> usize`
  - `fn sample_to_slice<R>(self: &Self, rng: & mut R, output: & mut [F])`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## rand_distr::multi::dirichlet::Error

*Enum*

Error type returned from [`Dirichlet::new`].

**Variants:**
- `AlphaTooShort` - `alpha.len() < 2`.
- `AlphaTooSmall` - `alpha <= 0.0` or `nan`.
- `AlphaSubnormal` - `alpha` is subnormal.
- `AlphaInfinite` - `alpha` is infinite.
- `FailedToCreateGamma` - Failed to create required Gamma distribution(s).
- `FailedToCreateBeta` - Failed to create required Beta distribition(s).
- `SizeTooSmall` - `size < 2`.



