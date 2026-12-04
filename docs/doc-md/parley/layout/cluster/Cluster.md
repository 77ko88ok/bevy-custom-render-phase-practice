**parley > layout > cluster > Cluster**

# Module: layout::cluster::Cluster

## Contents

**Functions**

- [`from_point`](#from_point) - Returns the cluster and side which is at the specified position in the given layout. If no cluster is

---

## parley::layout::cluster::Cluster::from_point

*Function*

Returns the cluster and side which is at the specified position in the given layout. If no cluster is
under the specified point but the point is within the overall layout area then it will return the nearest.

This is usually the expected behaviour when hit-testing clusers for text selection or caret positioning.

```rust
fn from_point(layout: &'a Layout<B>, x: f32, y: f32) -> Option<(Self, ClusterSide)>
```



