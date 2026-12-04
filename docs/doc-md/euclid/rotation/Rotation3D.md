**euclid > rotation > Rotation3D**

# Module: rotation::Rotation3D

## Contents

**Functions**

- [`quaternion`](#quaternion) - Creates a rotation around from a quaternion representation.

---

## euclid::rotation::Rotation3D::quaternion

*Function*

Creates a rotation around from a quaternion representation.

The parameters are a, b, c and r compose the quaternion `a*i + b*j + c*k + r`
where `a`, `b` and `c` describe the vector part and the last parameter `r` is
the real part.

The resulting quaternion is not necessarily normalized. See [`unit_quaternion`].

[`unit_quaternion`]: Self::unit_quaternion

```rust
fn quaternion(a: T, b: T, c: T, r: T) -> Self
```



