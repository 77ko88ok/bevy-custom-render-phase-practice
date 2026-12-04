**rand_distr > exponential > Exp**

# Module: exponential::Exp

## Contents

**Functions**

- [`new`](#new) - Construct a new `Exp` with the given shape parameter

---

## rand_distr::exponential::Exp::new

*Function*

Construct a new `Exp` with the given shape parameter
`lambda`.

# Remarks

For custom types `N` implementing the [`Float`] trait,
the case `lambda = 0` is handled as follows: each sample corresponds
to a sample from an `Exp1` multiplied by `1 / 0`. Primitive types
yield infinity, since `1 / 0 = infinity`.

The case `lambda = N::neg_zero()` returns an error, because `-0.0` is typically
produced through underflow of computations with a negative ideal result, and
because `1 / -0.0 = -infinity`.

```rust
fn new(lambda: F) -> Result<Exp<F>, Error>
```



