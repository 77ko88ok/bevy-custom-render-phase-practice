**glam > i32 > ivec4 > IVec4**

# Module: i32::ivec4::IVec4

## Contents

**Functions**

- [`checked_manhattan_distance`](#checked_manhattan_distance) - Computes the [manhattan distance] between two points.

---

## glam::i32::ivec4::IVec4::checked_manhattan_distance

*Function*

Computes the [manhattan distance] between two points.

This will returns [`None`] if the result is greater than [`u32::MAX`].

[manhattan distance]: https://en.wikipedia.org/wiki/Taxicab_geometry

```rust
fn checked_manhattan_distance(self: Self, rhs: Self) -> Option<u32>
```



