**rand_distr > pareto > Pareto**

# Module: pareto::Pareto

## Contents

**Functions**

- [`new`](#new) - Construct a new Pareto distribution with given `scale` and `shape`.

---

## rand_distr::pareto::Pareto::new

*Function*

Construct a new Pareto distribution with given `scale` and `shape`.

In the literature, `scale` is commonly written as x<sub>m</sub> or k and
`shape` is often written as α.

```rust
fn new(scale: F, shape: F) -> Result<Pareto<F>, Error>
```



