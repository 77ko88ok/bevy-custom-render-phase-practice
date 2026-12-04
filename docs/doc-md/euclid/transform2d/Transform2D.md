**euclid > transform2d > Transform2D**

# Module: transform2d::Transform2D

## Contents

**Functions**

- [`identity`](#identity) - Create an identity matrix:
- [`new`](#new) - Create a transform specifying its components in using the column-major-column-vector

---

## euclid::transform2d::Transform2D::identity

*Function*

Create an identity matrix:

```text
1 0
0 1
0 0
```

```rust
fn identity() -> Self
```



## euclid::transform2d::Transform2D::new

*Function*

Create a transform specifying its components in using the column-major-column-vector
matrix notation.

For example, the translation terms m31 and m32 are the last two parameters parameters.

```
use euclid::default::Transform2D;
let tx = 1.0;
let ty = 2.0;
let translation = Transform2D::new(
  1.0, 0.0,
  0.0, 1.0,
  tx,  ty,
);
```

```rust
fn new(m11: T, m12: T, m21: T, m22: T, m31: T, m32: T) -> Self
```



