**rand_distr > geometric > Geometric**

# Module: geometric::Geometric

## Contents

**Functions**

- [`new`](#new) - Construct a new `Geometric` distribution

---

## rand_distr::geometric::Geometric::new

*Function*

Construct a new `Geometric` distribution

The shape parameter `p` is the probability of success on each trial.

### Edge cases

If `p == 0.0` or `1.0 - p` rounds to `1.0` then sampling returns
`u64::MAX`.

```rust
fn new(p: f64) -> Result<Self, Error>
```



