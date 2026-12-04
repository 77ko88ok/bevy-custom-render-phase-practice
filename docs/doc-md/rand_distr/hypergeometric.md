**rand_distr > hypergeometric**

# Module: hypergeometric

## Contents

**Structs**

- [`Hypergeometric`](#hypergeometric) - The [hypergeometric distribution](https://en.wikipedia.org/wiki/Hypergeometric_distribution) `Hypergeometric(N, K, n)`.

**Enums**

- [`Error`](#error) - Error type returned from [`Hypergeometric::new`].

---

## rand_distr::hypergeometric::Error

*Enum*

Error type returned from [`Hypergeometric::new`].

**Variants:**
- `PopulationTooLarge` - `total_population_size` is too large, causing floating point underflow.
- `ProbabilityTooLarge` - `population_with_feature > total_population_size`.
- `SampleSizeTooLarge` - `sample_size > total_population_size`.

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



## rand_distr::hypergeometric::Hypergeometric

*Struct*

The [hypergeometric distribution](https://en.wikipedia.org/wiki/Hypergeometric_distribution) `Hypergeometric(N, K, n)`.

This is the distribution of successes in samples of size `n` drawn without
replacement from a population of size `N` containing `K` success states.

See the [binomial distribution](crate::Binomial) for the analogous distribution
for sampling with replacement. It is a good approximation when the population
size is much larger than the sample size.

# Density function

`f(k) = binomial(K, k) * binomial(N-K, n-k) / binomial(N, n)`,
where `binomial(a, b) = a! / (b! * (a - b)!)`.

# Plot

The following plot of the hypergeometric distribution illustrates the probability of drawing
`k` successes in `n = 10` draws from a population of `N = 50` items, of which either `K = 12`
or `K = 35` are successes.

![Hypergeometric distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/hypergeometric.svg)

# Example
```
use rand_distr::{Distribution, Hypergeometric};

let hypergeo = Hypergeometric::new(60, 24, 7).unwrap();
let v = hypergeo.sample(&mut rand::rng());
println!("{} is from a hypergeometric distribution", v);
```

**Methods:**

- `fn new(total_population_size: u64, population_with_feature: u64, sample_size: u64) -> Result<Self, Error>` - Constructs a new `Hypergeometric` with the shape parameters

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Distribution**
  - `fn sample<R>(self: &Self, rng: & mut R) -> u64`



