**glam > u16 > u16vec4 > U16Vec4**

# Module: u16::u16vec4::U16Vec4

## Contents

**Functions**

- [`checked_manhattan_distance`](#checked_manhattan_distance) - Computes the [manhattan distance] between two points.

---

## glam::u16::u16vec4::U16Vec4::checked_manhattan_distance

*Function*

Computes the [manhattan distance] between two points.

This will returns [`None`] if the result is greater than [`u16::MAX`].

[manhattan distance]: https://en.wikipedia.org/wiki/Taxicab_geometry

```rust
fn checked_manhattan_distance(self: Self, rhs: Self) -> Option<u16>
```



