**rand_distr > normal_inverse_gaussian > NormalInverseGaussian**

# Module: normal_inverse_gaussian::NormalInverseGaussian

## Contents

**Functions**

- [`new`](#new) - Construct a new `NormalInverseGaussian` distribution with the given alpha (tail heaviness) and

---

## rand_distr::normal_inverse_gaussian::NormalInverseGaussian::new

*Function*

Construct a new `NormalInverseGaussian` distribution with the given alpha (tail heaviness) and
beta (asymmetry) parameters.

Note: If subnormal numbers are not supported or are disabled, this sampler may panic or produce
incorrect output if alpha is close to the maximum finite float value.

```rust
fn new(alpha: F, beta: F) -> Result<NormalInverseGaussian<F>, Error>
```



