**rand_distr > hypergeometric > Hypergeometric**

# Module: hypergeometric::Hypergeometric

## Contents

**Functions**

- [`new`](#new) - Constructs a new `Hypergeometric` with the shape parameters

---

## rand_distr::hypergeometric::Hypergeometric::new

*Function*

Constructs a new `Hypergeometric` with the shape parameters
`N = total_population_size`,
`K = population_with_feature`,
`n = sample_size`.

```rust
fn new(total_population_size: u64, population_with_feature: u64, sample_size: u64) -> Result<Self, Error>
```



