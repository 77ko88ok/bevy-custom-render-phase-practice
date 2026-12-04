**bevy_shape > polygon**

# Module: polygon

## Contents

**Functions**

- [`is_polygon_simple`](#is_polygon_simple) - Tests whether the `vertices` describe a simple polygon.

---

## bevy_shape::polygon::is_polygon_simple

*Function*

Tests whether the `vertices` describe a simple polygon.
The last vertex must not be equal to the first vertex.

A polygon is simple if it is not self intersecting and not self tangent.
As such, no two edges of the polygon may cross each other and each vertex must not lie on another edge.

Any 'polygon' with less than three vertices is simple.

The algorithm used is the Shamos-Hoey algorithm, a version of the Bentley-Ottman algorithm adapted to only detect whether any intersections exist.
This function will run in O(n * log n)

```rust
fn is_polygon_simple(vertices: &[bevy_math::Vec2]) -> bool
```



