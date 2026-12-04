**taffy > tree > taffy_tree > TaffyTree**

# Module: tree::taffy_tree::TaffyTree

## Contents

**Functions**

- [`compute_layout_with_measure`](#compute_layout_with_measure) - Updates the stored layout of the provided `node` and its children
- [`layout`](#layout) - Return this node layout relative to its parent

---

## taffy::tree::taffy_tree::TaffyTree::compute_layout_with_measure

*Function*

Updates the stored layout of the provided `node` and its children

```rust
fn compute_layout_with_measure<MeasureFunction>(self: & mut Self, node_id: NodeId, available_space: Size<AvailableSpace>, measure_function: MeasureFunction) -> Result<(), TaffyError>
```



## taffy::tree::taffy_tree::TaffyTree::layout

*Function*

Return this node layout relative to its parent

```rust
fn layout(self: &Self, node: NodeId) -> TaffyResult<&Layout>
```



