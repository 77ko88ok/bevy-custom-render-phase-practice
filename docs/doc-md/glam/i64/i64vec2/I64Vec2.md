**glam > i64 > i64vec2 > I64Vec2**

# Module: i64::i64vec2::I64Vec2

## Contents

**Functions**

- [`checked_manhattan_distance`](#checked_manhattan_distance) - Computes the [manhattan distance] between two points.

---

## glam::i64::i64vec2::I64Vec2::checked_manhattan_distance

*Function*

Computes the [manhattan distance] between two points.

This will returns [`None`] if the result is greater than [`u64::MAX`].

[manhattan distance]: https://en.wikipedia.org/wiki/Taxicab_geometry

```rust
fn checked_manhattan_distance(self: Self, rhs: Self) -> Option<u64>
```



