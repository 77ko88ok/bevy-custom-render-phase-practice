**pxfm > pow**

# Module: pow

## Contents

**Functions**

- [`f_pow`](#f_pow) - Power function
- [`pow`](#pow) - Pow for given value for const context.

---

## pxfm::pow::f_pow

*Function*

Power function

max found ULP 0.5

```rust
fn f_pow(x: f64, y: f64) -> f64
```



## pxfm::pow::pow

*Function*

Pow for given value for const context.
This is simplified version just to make a good approximation on const context.

```rust
fn pow(d: f64, n: f64) -> f64
```



