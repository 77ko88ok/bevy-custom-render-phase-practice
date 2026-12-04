**rand_distr > poisson > Poisson**

# Module: poisson::Poisson

## Contents

**Functions**

- [`new`](#new) - Construct a new `Poisson` with the given shape parameter

---

## rand_distr::poisson::Poisson::new

*Function*

Construct a new `Poisson` with the given shape parameter
`lambda`.

The maximum allowed lambda is [MAX_LAMBDA](Self::MAX_LAMBDA).

```rust
fn new(lambda: F) -> Result<Poisson<F>, Error>
```



