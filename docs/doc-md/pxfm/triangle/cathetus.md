**pxfm > triangle > cathetus**

# Module: triangle::cathetus

## Contents

**Functions**

- [`f_cathetus`](#f_cathetus) - Computes the missing leg of a right triangle

---

## pxfm::triangle::cathetus::f_cathetus

*Function*

Computes the missing leg of a right triangle

Given a hypotenuse `x` and a known leg `y`, returns
`sqrt(x^2 - y^2)` = the length of the other leg.

Domain: requires `|x| >= |y|`. Returns NaN if the input
is outside this range.

```rust
fn f_cathetus(x: f64, y: f64) -> f64
```



