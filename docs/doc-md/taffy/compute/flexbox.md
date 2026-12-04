**taffy > compute > flexbox**

# Module: compute::flexbox

## Contents

**Functions**

- [`compute_flexbox_layout`](#compute_flexbox_layout) - Computes the layout of a box according to the flexbox algorithm

---

## taffy::compute::flexbox::compute_flexbox_layout

*Function*

Computes the layout of a box according to the flexbox algorithm

```rust
fn compute_flexbox_layout<impl LayoutFlexboxContainer>(tree: & mut impl Trait, node: crate::tree::NodeId, inputs: crate::tree::LayoutInput) -> crate::tree::LayoutOutput
```



