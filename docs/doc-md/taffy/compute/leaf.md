**taffy > compute > leaf**

# Module: compute::leaf

## Contents

**Functions**

- [`compute_leaf_layout`](#compute_leaf_layout) - Compute the size of a leaf node (node with no children)

---

## taffy::compute::leaf::compute_leaf_layout

*Function*

Compute the size of a leaf node (node with no children)

```rust
fn compute_leaf_layout<MeasureFunction, impl CoreStyle, impl Fn(*const (), f32) -> f32>(inputs: crate::tree::LayoutInput, style: &impl Trait, resolve_calc_value: impl Trait, measure_function: MeasureFunction) -> crate::tree::LayoutOutput
```



