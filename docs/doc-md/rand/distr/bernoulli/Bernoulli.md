**rand > distr > bernoulli > Bernoulli**

# Module: distr::bernoulli::Bernoulli

## Contents

**Functions**

- [`new`](#new) - Construct a new `Bernoulli` with the given probability of success `p`.

---

## rand::distr::bernoulli::Bernoulli::new

*Function*

Construct a new `Bernoulli` with the given probability of success `p`.

# Precision

For `p = 1.0`, the resulting distribution will always generate true.
For `p = 0.0`, the resulting distribution will always generate false.

This method is accurate for any input `p` in the range `[0, 1]` which is
a multiple of 2<sup>-64</sup>. (Note that not all multiples of
2<sup>-64</sup> in `[0, 1]` can be represented as a `f64`.)

```rust
fn new(p: f64) -> Result<Bernoulli, BernoulliError>
```



