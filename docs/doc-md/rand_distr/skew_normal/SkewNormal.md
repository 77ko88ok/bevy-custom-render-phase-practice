**rand_distr > skew_normal > SkewNormal**

# Module: skew_normal::SkewNormal

## Contents

**Functions**

- [`new`](#new) - Construct, from location, scale and shape.

---

## rand_distr::skew_normal::SkewNormal::new

*Function*

Construct, from location, scale and shape.

Parameters:

-   location (unrestricted)
-   scale (must be finite and larger than zero)
-   shape (must be finite)

```rust
fn new(location: F, scale: F, shape: F) -> Result<SkewNormal<F>, Error>
```



