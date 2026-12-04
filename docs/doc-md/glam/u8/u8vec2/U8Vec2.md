**glam > u8 > u8vec2 > U8Vec2**

# Module: u8::u8vec2::U8Vec2

## Contents

**Functions**

- [`checked_manhattan_distance`](#checked_manhattan_distance) - Computes the [manhattan distance] between two points.

---

## glam::u8::u8vec2::U8Vec2::checked_manhattan_distance

*Function*

Computes the [manhattan distance] between two points.

This will returns [`None`] if the result is greater than [`u8::MAX`].

[manhattan distance]: https://en.wikipedia.org/wiki/Taxicab_geometry

```rust
fn checked_manhattan_distance(self: Self, rhs: Self) -> Option<u8>
```



