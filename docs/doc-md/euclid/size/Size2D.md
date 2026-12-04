**euclid > size > Size2D**

# Module: size::Size2D

## Contents

**Functions**

- [`ceil`](#ceil) - Rounds each component to the smallest integer equal or greater than the original value.
- [`floor`](#floor) - Rounds each component to the biggest integer equal or lower than the original value.
- [`round`](#round) - Rounds each component to the nearest integer value.

---

## euclid::size::Size2D::ceil

*Function*

Rounds each component to the smallest integer equal or greater than the original value.

This behavior is preserved for negative values (unlike the basic cast).

```rust
# use euclid::size2;
enum Mm {}

assert_eq!(size2::<_, Mm>(-0.1, -0.8).ceil(), size2::<_, Mm>(0.0, 0.0))
```

```rust
fn ceil(self: Self) -> Self
```



## euclid::size::Size2D::floor

*Function*

Rounds each component to the biggest integer equal or lower than the original value.

This behavior is preserved for negative values (unlike the basic cast).

```rust
# use euclid::size2;
enum Mm {}

assert_eq!(size2::<_, Mm>(-0.1, -0.8).floor(), size2::<_, Mm>(-1.0, -1.0))
```

```rust
fn floor(self: Self) -> Self
```



## euclid::size::Size2D::round

*Function*

Rounds each component to the nearest integer value.

This behavior is preserved for negative values (unlike the basic cast).

```rust
# use euclid::size2;
enum Mm {}

assert_eq!(size2::<_, Mm>(-0.1, -0.8).round(), size2::<_, Mm>(0.0, -1.0))
```

```rust
fn round(self: Self) -> Self
```



