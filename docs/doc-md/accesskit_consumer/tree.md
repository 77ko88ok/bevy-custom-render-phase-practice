**accesskit_consumer > tree**

# Module: tree

## Contents

**Structs**

- [`State`](#state)
- [`Tree`](#tree)

**Traits**

- [`ChangeHandler`](#changehandler)

---

## accesskit_consumer::tree::ChangeHandler

*Trait*

**Methods:**

- `node_added`
- `node_updated`
- `focus_moved`
- `node_removed`



## accesskit_consumer::tree::State

*Struct*

**Methods:**

- `fn has_node(self: &Self, id: NodeId) -> bool`
- `fn node_by_id(self: &Self, id: NodeId) -> Option<Node>`
- `fn node_by_tree_local_id(self: &Self, local_node_id: LocalNodeId, tree_id: TreeId) -> Option<Node>`
- `fn root_id(self: &Self) -> NodeId`
- `fn root(self: &Self) -> Node`
- `fn subtree_root(self: &Self, tree_id: TreeId) -> Option<NodeId>` - Returns the root NodeId of the subtree with the given TreeId, if it exists.
- `fn is_host_focused(self: &Self) -> bool`
- `fn focus_id_in_tree(self: &Self) -> NodeId`
- `fn focus_in_tree(self: &Self) -> Node`
- `fn focus_id(self: &Self) -> Option<NodeId>`
- `fn focus(self: &Self) -> Option<Node>`
- `fn active_dialog(self: &Self) -> Option<Node>`
- `fn toolkit_name(self: &Self) -> &str`
- `fn toolkit_version(self: &Self) -> Option<&str>`
- `fn locate_node(self: &Self, node_id: NodeId) -> Option<(LocalNodeId, TreeId)>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## accesskit_consumer::tree::Tree

*Struct*

**Methods:**

- `fn new(initial_state: TreeUpdate, is_host_focused: bool) -> Self`
- `fn update_and_process_changes<impl ChangeHandler>(self: & mut Self, update: TreeUpdate, handler: & mut impl Trait)`
- `fn update_host_focus_state_and_process_changes<impl ChangeHandler>(self: & mut Self, is_host_focused: bool, handler: & mut impl Trait)`
- `fn state(self: &Self) -> &State`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



