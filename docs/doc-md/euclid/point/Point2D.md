**euclid > point > Point2D**

# Module: point::Point2D

## Contents

**Functions**

- [`ceil`](#ceil) - Rounds each component to the smallest integer equal or greater than the original value.
- [`floor`](#floor) - Rounds each component to the biggest integer equal or lower than the original value.
- [`origin`](#origin) - Constructor, setting all components to zero.
- [`round`](#round) - Rounds each component to the nearest integer value.

---

## euclid::point::Point2D::ceil

*Function*

Rounds each component to the smallest integer equal or greater than the original value.

This behavior is preserved for negative values (unlike the basic cast).

```rust
# use euclid::point2;
enum Mm {}

assert_eq!(point2::<_, Mm>(-0.1, -0.8).ceil(), point2::<_, Mm>(0.0, 0.0))
```

```rust
fn ceil(self: Self) -> Self
```



## euclid::point::Point2D::floor

*Function*

Rounds each component to the biggest integer equal or lower than the original value.

This behavior is preserved for negative values (unlike the basic cast).

```rust
# use euclid::point2;
enum Mm {}

assert_eq!(point2::<_, Mm>(-0.1, -0.8).floor(), point2::<_, Mm>(-1.0, -1.0))
```

```rust
fn floor(self: Self) -> Self
```



## euclid::point::Point2D::origin

*Function*

Constructor, setting all components to zero.

```rust
fn origin() -> Self
```



## euclid::point::Point2D::round

*Function*

Rounds each component to the nearest integer value.

This behavior is preserved for negative values (unlike the basic cast).

```rust
# use euclid::point2;
enum Mm {}

assert_eq!(point2::<_, Mm>(-0.1, -0.8).round(), point2::<_, Mm>(0.0, -1.0))
```

```rust
fn round(self: Self) -> Self
```



