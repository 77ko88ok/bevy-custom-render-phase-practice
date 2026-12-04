**taffy > compute > block**

# Module: compute::block

## Contents

**Structs**

- [`BlockContext`](#blockcontext) - Context for each individual Block within a Block Formatting Context
- [`BlockFormattingContext`](#blockformattingcontext) - Context for positioning Block and Float boxes within a Block Formatting Context

**Functions**

- [`compute_block_layout`](#compute_block_layout) - Computes the layout of [`LayoutPartialTree`] according to the block layout algorithm

---

## taffy::compute::block::BlockContext

*Struct*

Context for each individual Block within a Block Formatting Context

Contains a mutable reference to the BlockFormattingContext + block-specific data

**Generic Parameters:**
- 'bfc

**Methods:**

- `fn sub_context(self: & mut Self, additional_y_offset: f32, insets: [f32; 2]) -> BlockContext` - Create a sub-`BlockContext` for a child block node
- `fn is_bfc_root(self: &Self) -> bool` - Returns whether this block is the root block of it's Block Formatting Context



## taffy::compute::block::BlockFormattingContext

*Struct*

Context for positioning Block and Float boxes within a Block Formatting Context

**Methods:**

- `fn new() -> Self` - Create a new `BlockFormattingContext` with the specified width constraint
- `fn root_block_context(self: & mut Self) -> BlockContext` - Create an initial `BlockContext` for this `BlockFormattingContext`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## taffy::compute::block::compute_block_layout

*Function*

Computes the layout of [`LayoutPartialTree`] according to the block layout algorithm

```rust
fn compute_block_layout<impl LayoutBlockContainer>(tree: & mut impl Trait, node_id: crate::tree::NodeId, inputs: crate::tree::LayoutInput, block_ctx: Option<& mut BlockContext>) -> crate::tree::LayoutOutput
```



