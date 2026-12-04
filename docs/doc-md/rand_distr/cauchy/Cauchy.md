**rand_distr > cauchy > Cauchy**

# Module: cauchy::Cauchy

## Contents

**Functions**

- [`new`](#new) - Construct a new `Cauchy` with the given shape parameters

---

## rand_distr::cauchy::Cauchy::new

*Function*

Construct a new `Cauchy` with the given shape parameters
`median` the peak location and `scale` the scale factor.

```rust
fn new(median: F, scale: F) -> Result<Cauchy<F>, Error>
```



