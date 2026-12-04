**taffy > tree > taffy_tree**

# Module: tree::taffy_tree

## Contents

**Structs**

- [`TaffyTree`](#taffytree) - An entire tree of UI nodes. The entry point to Taffy's high-level API.
- [`TaffyTreeChildIter`](#taffytreechilditer) - Iterator that wraps a slice of nodes, lazily converting them to u64

**Enums**

- [`TaffyError`](#taffyerror) - An error that occurs while trying to access or modify a node's children by index.

**Type Aliases**

- [`TaffyResult`](#taffyresult) - The error Taffy generates on invalid operations

---

## taffy::tree::taffy_tree::TaffyError

*Enum*

An error that occurs while trying to access or modify a node's children by index.

**Variants:**
- `ChildIndexOutOfBounds{ parent: crate::tree::NodeId, child_index: usize, child_count: usize }` - The parent node does not have a child at `child_index`. It only has `child_count` children
- `InvalidParentNode(crate::tree::NodeId)` - The parent node was not found in the [`TaffyTree`](crate::TaffyTree) instance.
- `InvalidChildNode(crate::tree::NodeId)` - The child node was not found in the [`TaffyTree`](crate::TaffyTree) instance.
- `InvalidInputNode(crate::tree::NodeId)` - The supplied node was not found in the [`TaffyTree`](crate::TaffyTree) instance.

**Traits:** Eq, Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## taffy::tree::taffy_tree::TaffyResult

*Type Alias*: `Result<T, TaffyError>`

The error Taffy generates on invalid operations



## taffy::tree::taffy_tree::TaffyTree

*Struct*

An entire tree of UI nodes. The entry point to Taffy's high-level API.

Allows you to build a tree of UI nodes, run Taffy's layout algorithms over that tree, and then access the resultant layout.]

**Generic Parameters:**
- NodeContext

**Methods:**

- `fn new() -> Self` - Creates a new [`TaffyTree`]
- `fn with_capacity(capacity: usize) -> Self` - Creates a new [`TaffyTree`] that can store `capacity` nodes before reallocation
- `fn enable_rounding(self: & mut Self)` - Enable rounding of layout values. Rounding is enabled by default.
- `fn disable_rounding(self: & mut Self)` - Disable rounding of layout values. Rounding is enabled by default.
- `fn new_leaf(self: & mut Self, layout: Style) -> TaffyResult<NodeId>` - Creates and adds a new unattached leaf node to the tree, and returns the node of the new node
- `fn new_leaf_with_context(self: & mut Self, layout: Style, context: NodeContext) -> TaffyResult<NodeId>` - Creates and adds a new unattached leaf node to the tree, and returns the [`NodeId`] of the new node
- `fn new_with_children(self: & mut Self, layout: Style, children: &[NodeId]) -> TaffyResult<NodeId>` - Creates and adds a new node, which may have any number of `children`
- `fn clear(self: & mut Self)` - Drops all nodes in the tree
- `fn remove(self: & mut Self, node: NodeId) -> TaffyResult<NodeId>` - Remove a specific node from the tree and drop it
- `fn set_node_context(self: & mut Self, node: NodeId, measure: Option<NodeContext>) -> TaffyResult<()>` - Sets the context data associated with the node
- `fn get_node_context(self: &Self, node: NodeId) -> Option<&NodeContext>` - Gets a reference to the the context data associated with the node
- `fn get_node_context_mut(self: & mut Self, node: NodeId) -> Option<& mut NodeContext>` - Gets a mutable reference to the the context data associated with the node
- `fn get_disjoint_node_context_mut<const N>(self: & mut Self, keys: [NodeId; N]) -> Option<[& mut NodeContext; N]>` - Gets mutable references to the the context data associated with the nodes. All keys must be valid and disjoint, otherwise None is returned.
- `fn add_child(self: & mut Self, parent: NodeId, child: NodeId) -> TaffyResult<()>` - Adds a `child` node under the supplied `parent`
- `fn insert_child_at_index(self: & mut Self, parent: NodeId, child_index: usize, child: NodeId) -> TaffyResult<()>` - Inserts a `child` node at the given `child_index` under the supplied `parent`, shifting all children after it to the right.
- `fn set_children(self: & mut Self, parent: NodeId, children: &[NodeId]) -> TaffyResult<()>` - Directly sets the `children` of the supplied `parent`
- `fn remove_child(self: & mut Self, parent: NodeId, child: NodeId) -> TaffyResult<NodeId>` - Removes the `child` of the parent `node`
- `fn remove_child_at_index(self: & mut Self, parent: NodeId, child_index: usize) -> TaffyResult<NodeId>` - Removes the child at the given `index` from the `parent`
- `fn remove_children_range<R>(self: & mut Self, parent: NodeId, range: R) -> TaffyResult<()>` - Removes children at the given range from the `parent`
- `fn replace_child_at_index(self: & mut Self, parent: NodeId, child_index: usize, new_child: NodeId) -> TaffyResult<NodeId>` - Replaces the child at the given `child_index` from the `parent` node with the new `child` node
- `fn child_at_index(self: &Self, parent: NodeId, child_index: usize) -> TaffyResult<NodeId>` - Returns the child node of the parent `node` at the provided `child_index`
- `fn total_node_count(self: &Self) -> usize` - Returns the total number of nodes in the tree
- `fn parent(self: &Self, child_id: NodeId) -> Option<NodeId>` - Returns the `NodeId` of the parent node of the specified node (if it exists)
- `fn children(self: &Self, parent: NodeId) -> TaffyResult<std::vec::Vec<NodeId>>` - Returns a list of children that belong to the parent node
- `fn set_style(self: & mut Self, node: NodeId, style: Style) -> TaffyResult<()>` - Sets the [`Style`] of the provided `node`
- `fn style(self: &Self, node: NodeId) -> TaffyResult<&Style>` - Gets the [`Style`] of the provided `node`
- `fn layout(self: &Self, node: NodeId) -> TaffyResult<&Layout>` - Return this node layout relative to its parent
- `fn unrounded_layout(self: &Self, node: NodeId) -> &Layout` - Returns this node layout with unrounded values relative to its parent.
- `fn mark_dirty(self: & mut Self, node: NodeId) -> TaffyResult<()>` - Marks the layout of this node and its ancestors as outdated
- `fn dirty(self: &Self, node: NodeId) -> TaffyResult<bool>` - Indicates whether the layout of this node needs to be recomputed
- `fn compute_layout_with_measure<MeasureFunction>(self: & mut Self, node_id: NodeId, available_space: Size<AvailableSpace>, measure_function: MeasureFunction) -> Result<(), TaffyError>` - Updates the stored layout of the provided `node` and its children
- `fn compute_layout(self: & mut Self, node: NodeId, available_space: Size<AvailableSpace>) -> Result<(), TaffyError>` - Updates the stored layout of the provided `node` and its children
- `fn print_tree(self: & mut Self, root: NodeId)` - Prints a debug representation of the tree's layout

**Traits:** TraverseTree

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **CacheTree**
  - `fn cache_get(self: & mut Self, node_id: NodeId, input: &LayoutInput) -> Option<LayoutOutput>`
  - `fn cache_store(self: & mut Self, node_id: NodeId, input: &LayoutInput, layout_output: LayoutOutput)`
  - `fn cache_clear(self: & mut Self, node_id: NodeId)`
- **Default**
  - `fn default() -> TaffyTree<()>`
- **PrintTree**
  - `fn get_debug_label(self: &Self, node_id: NodeId) -> &'static str`
  - `fn get_final_layout(self: &Self, node_id: NodeId) -> Layout`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **TraversePartialTree**
  - `fn child_ids(self: &Self, parent_node_id: NodeId) -> <Self as >::ChildIter`
  - `fn child_count(self: &Self, parent_node_id: NodeId) -> usize`
  - `fn get_child_id(self: &Self, parent_node_id: NodeId, id: usize) -> NodeId`



## taffy::tree::taffy_tree::TaffyTreeChildIter

*Struct*

Iterator that wraps a slice of nodes, lazily converting them to u64

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`



