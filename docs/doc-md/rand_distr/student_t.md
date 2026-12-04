**rand_distr > student_t**

# Module: student_t

## Contents

**Structs**

- [`StudentT`](#studentt) - The [Student t-distribution](https://en.wikipedia.org/wiki/Student%27s_t-distribution) `t(ν)`.

---

## rand_distr::student_t::StudentT

*Struct*

The [Student t-distribution](https://en.wikipedia.org/wiki/Student%27s_t-distribution) `t(ν)`.

The t-distribution is a continuous probability distribution
parameterized by degrees of freedom `ν` (`nu`), which
arises when estimating the mean of a normally-distributed
population in situations where the sample size is small and
the population's standard deviation is unknown.
It is widely used in hypothesis testing.

For `ν = 1`, this is equivalent to the standard
[`Cauchy`](crate::Cauchy) distribution,
and as `ν` diverges to infinity, `t(ν)` converges to
[`StandardNormal`](crate::StandardNormal).

# Plot

The plot shows the t-distribution with various degrees of freedom.

![T-distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/student_t.svg)

# Example

```
use rand_distr::{StudentT, Distribution};

let t = StudentT::new(11.0).unwrap();
let v = t.sample(&mut rand::rng());
println!("{} is from a t(11) distribution", v)
```

**Generic Parameters:**
- F

**Methods:**

- `fn new(nu: F) -> Result<StudentT<F>, ChiSquaredError>` - Create a new Student t-distribution with `ν` (nu)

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



