**rand_distr > binomial > Binomial**

# Module: binomial::Binomial

## Contents

**Functions**

- [`new`](#new) - Construct a new `Binomial` with the given shape parameters `n` (number

---

## rand_distr::binomial::Binomial::new

*Function*

Construct a new `Binomial` with the given shape parameters `n` (number
of trials) and `p` (probability of success).

```rust
fn new(n: u64, p: f64) -> Result<Binomial, Error>
```



