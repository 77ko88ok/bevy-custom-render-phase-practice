**hexasphere > Triangle**

# Module: Triangle

## Contents

**Functions**

- [`new`](#new)

---

## hexasphere::Triangle::new

*Function*


Creates a new `Triangle` given the necessary data.

- The fields `a`, `b`, and `c` are the indices into
  [`BaseShape::initial_points()`] which are the vertices
  of this triangle.
  Note that this crate assumes
  points are in a counter-clockwise ordering.
- The fields `ab_edge`, `bc_edge`, `ca_edge` mark the
  index of the edge which `a`/`b`, `b`/`c`, and `c`/`a`
  border respectively. While theoretically you could give
  each triangle its own edge, sharing edges between triangles
  saves on memory footprint and performance.

  There is no explicit list of edges; they are defined by how
  they are used here. However, the total number of edges must
  be specified in [`BaseShape::EDGES`], and all edge indices
  from 0 to `EDGES - 1` must be used.


```rust
fn new(a: u32, b: u32, c: u32, ab_edge: usize, bc_edge: usize, ca_edge: usize) -> Self
```



