**taffy > compute**

# Module: compute

## Contents

**Functions**

- [`compute_cached_layout`](#compute_cached_layout) - Attempts to find a cached layout for the specified node and layout inputs.
- [`compute_hidden_layout`](#compute_hidden_layout) - Creates a layout for this node and its children, recursively.
- [`compute_root_layout`](#compute_root_layout) - Compute layout for the root node in the tree
- [`round_layout`](#round_layout) - Rounds the calculated layout to exact pixel values

---

## taffy::compute::compute_cached_layout

*Function*

Attempts to find a cached layout for the specified node and layout inputs.

Uses the provided closure to compute the layout (and then stores the result in the cache) if no cached layout is found.

```rust
fn compute_cached_layout<Tree, ComputeFunction>(tree: & mut Tree, node: crate::tree::NodeId, inputs: crate::tree::LayoutInput, compute_uncached: ComputeFunction) -> crate::tree::LayoutOutput
```



## taffy::compute::compute_hidden_layout

*Function*

Creates a layout for this node and its children, recursively.
Each hidden node has zero size and is placed at the origin

```rust
fn compute_hidden_layout<impl LayoutPartialTree + CacheTree>(tree: & mut impl Trait, node: crate::tree::NodeId) -> crate::tree::LayoutOutput
```



## taffy::compute::compute_root_layout

*Function*

Compute layout for the root node in the tree

```rust
fn compute_root_layout<impl LayoutPartialTree>(tree: & mut impl Trait, root: crate::tree::NodeId, available_space: crate::geometry::Size<crate::style::AvailableSpace>)
```



## taffy::compute::round_layout

*Function*

Rounds the calculated layout to exact pixel values

In order to ensure that no gaps in the layout are introduced we:
  - Always round based on the cumulative x/y coordinates (relative to the viewport) rather than
    parent-relative coordinates
  - Compute width/height by first rounding the top/bottom/left/right and then computing the difference
    rather than rounding the width/height directly

See <https://github.com/facebook/yoga/commit/aa5b296ac78f7a22e1aeaf4891243c6bb76488e2> for more context

In order to prevent innacuracies caused by rounding already-rounded values, we read from `unrounded_layout`
and write to `final_layout`.

```rust
fn round_layout<impl RoundTree>(tree: & mut impl Trait, node_id: crate::tree::NodeId)
```



