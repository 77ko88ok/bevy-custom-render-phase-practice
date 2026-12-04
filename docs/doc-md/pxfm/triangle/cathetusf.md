**pxfm > triangle > cathetusf**

# Module: triangle::cathetusf

## Contents

**Functions**

- [`f_cathetusf`](#f_cathetusf) - Computes the missing leg of a right triangle

---

## pxfm::triangle::cathetusf::f_cathetusf

*Function*

Computes the missing leg of a right triangle

Given a hypotenuse `x` and a known leg `y`, returns
`sqrt(x^2 - y^2)` = the length of the other leg.

Domain: requires `|x| >= |y|`. Returns NaN if the input
is outside this range.

```rust
fn f_cathetusf(x: f32, y: f32) -> f32
```



