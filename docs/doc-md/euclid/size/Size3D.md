**euclid > size > Size3D**

# Module: size::Size3D

## Contents

**Functions**

- [`ceil`](#ceil) - Rounds each component to the smallest integer equal or greater than the original value.
- [`floor`](#floor) - Rounds each component to the biggest integer equal or lower than the original value.
- [`round`](#round) - Rounds each component to the nearest integer value.

---

## euclid::size::Size3D::ceil

*Function*

Rounds each component to the smallest integer equal or greater than the original value.

This behavior is preserved for negative values (unlike the basic cast).

```rust
# use euclid::size3;
enum Mm {}

assert_eq!(size3::<_, Mm>(-0.1, -0.8, 0.4).ceil(), size3::<_, Mm>(0.0, 0.0, 1.0))
```

```rust
fn ceil(self: Self) -> Self
```



## euclid::size::Size3D::floor

*Function*

Rounds each component to the biggest integer equal or lower than the original value.

This behavior is preserved for negative values (unlike the basic cast).

```rust
# use euclid::size3;
enum Mm {}

assert_eq!(size3::<_, Mm>(-0.1, -0.8, 0.4).floor(), size3::<_, Mm>(-1.0, -1.0, 0.0))
```

```rust
fn floor(self: Self) -> Self
```



## euclid::size::Size3D::round

*Function*

Rounds each component to the nearest integer value.

This behavior is preserved for negative values (unlike the basic cast).

```rust
# use euclid::size3;
enum Mm {}

assert_eq!(size3::<_, Mm>(-0.1, -0.8, 0.4).round(), size3::<_, Mm>(0.0, -1.0, 0.0))
```

```rust
fn round(self: Self) -> Self
```



