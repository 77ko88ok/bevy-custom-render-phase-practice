**euclid > transform3d > Transform3D**

# Module: transform3d::Transform3D

## Contents

**Functions**

- [`identity`](#identity) - Creates an identity matrix:
- [`is_2d`](#is_2d) - Returns `true` if this transform can be represented with a `Transform2D`.

---

## euclid::transform3d::Transform3D::identity

*Function*

Creates an identity matrix:

```text
1 0 0 0
0 1 0 0
0 0 1 0
0 0 0 1
```

```rust
fn identity() -> Self
```



## euclid::transform3d::Transform3D::is_2d

*Function*

Returns `true` if this transform can be represented with a `Transform2D`.

See <https://drafts.csswg.org/css-transforms/#2d-transform>

```rust
fn is_2d(self: &Self) -> bool
```



