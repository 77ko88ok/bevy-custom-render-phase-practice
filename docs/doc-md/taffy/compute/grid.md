**taffy > compute > grid**

# Module: compute::grid

## Contents

**Functions**

- [`compute_grid_layout`](#compute_grid_layout) - Grid layout algorithm

---

## taffy::compute::grid::compute_grid_layout

*Function*

Grid layout algorithm
This consists of a few phases:
  - Resolving the explicit grid
  - Placing items (which also resolves the implicit grid)
  - Track (row/column) sizing
  - Alignment & Final item placement

```rust
fn compute_grid_layout<Tree>(tree: & mut Tree, node: crate::tree::NodeId, inputs: crate::tree::LayoutInput) -> crate::tree::LayoutOutput
```



