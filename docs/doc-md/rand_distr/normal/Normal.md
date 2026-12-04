**rand_distr > normal > Normal**

# Module: normal::Normal

## Contents

**Functions**

- [`new`](#new) - Construct, from mean and standard deviation

---

## rand_distr::normal::Normal::new

*Function*

Construct, from mean and standard deviation

Parameters:

-   mean (`μ`, unrestricted)
-   standard deviation (`σ`, must be finite)

```rust
fn new(mean: F, std_dev: F) -> Result<Normal<F>, Error>
```



