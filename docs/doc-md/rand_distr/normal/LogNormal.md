**rand_distr > normal > LogNormal**

# Module: normal::LogNormal

## Contents

**Functions**

- [`new`](#new) - Construct, from (log-space) mean and standard deviation

---

## rand_distr::normal::LogNormal::new

*Function*

Construct, from (log-space) mean and standard deviation

Parameters are the "standard" log-space measures (these are the mean
and standard deviation of the logarithm of samples):

-   `mu` (`μ`, unrestricted) is the mean of the underlying distribution
-   `sigma` (`σ`, must be finite) is the standard deviation of the
    underlying Normal distribution

```rust
fn new(mu: F, sigma: F) -> Result<LogNormal<F>, Error>
```



