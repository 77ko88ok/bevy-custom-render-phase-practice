**taffy > tree > traits**

# Module: tree::traits

## Contents

**Traits**

- [`CacheTree`](#cachetree) - Trait used by the `compute_cached_layout` method which allows cached layout results to be stored and retrieved.
- [`LayoutBlockContainer`](#layoutblockcontainer) - Extends [`LayoutPartialTree`] with getters for the styles required for CSS Block layout
- [`LayoutFlexboxContainer`](#layoutflexboxcontainer) - Extends [`LayoutPartialTree`] with getters for the styles required for Flexbox layout
- [`LayoutGridContainer`](#layoutgridcontainer) - Extends [`LayoutPartialTree`] with getters for the styles required for CSS Grid layout
- [`LayoutPartialTree`](#layoutpartialtree) - Any type that implements [`LayoutPartialTree`] can be laid out using [Taffy's algorithms](crate::compute)
- [`PrintTree`](#printtree) - Trait used by the `print_tree` method which prints a debug representation
- [`RoundTree`](#roundtree) - Trait used by the `round_layout` method which takes a tree of unrounded float-valued layouts and performs
- [`TraversePartialTree`](#traversepartialtree) - Taffy's abstraction for downward tree traversal.
- [`TraverseTree`](#traversetree) - A marker trait which extends `TraversePartialTree`

---

## taffy::tree::traits::CacheTree

*Trait*

Trait used by the `compute_cached_layout` method which allows cached layout results to be stored and retrieved.

The `Cache` struct implements a per-node cache that is compatible with this trait.

**Methods:**

- `cache_get`: Try to retrieve a cached result from the cache
- `cache_store`: Store a computed size in the cache
- `cache_clear`: Clear all cache entries for the node



## taffy::tree::traits::LayoutBlockContainer

*Trait*

Extends [`LayoutPartialTree`] with getters for the styles required for CSS Block layout

**Methods:**

- `BlockContainerStyle`: The style type representing the CSS Block container's styles
- `BlockItemStyle`: The style type representing each CSS Block item's styles
- `get_block_container_style`: Get the container's styles
- `get_block_child_style`: Get the child's styles
- `compute_block_child_layout`: Compute the specified node's size or full layout given the specified constraints



## taffy::tree::traits::LayoutFlexboxContainer

*Trait*

Extends [`LayoutPartialTree`] with getters for the styles required for Flexbox layout

**Methods:**

- `FlexboxContainerStyle`: The style type representing the Flexbox container's styles
- `FlexboxItemStyle`: The style type representing each Flexbox item's styles
- `get_flexbox_container_style`: Get the container's styles
- `get_flexbox_child_style`: Get the child's styles



## taffy::tree::traits::LayoutGridContainer

*Trait*

Extends [`LayoutPartialTree`] with getters for the styles required for CSS Grid layout

**Methods:**

- `GridContainerStyle`: The style type representing the CSS Grid container's styles
- `GridItemStyle`: The style type representing each CSS Grid item's styles
- `get_grid_container_style`: Get the container's styles
- `get_grid_child_style`: Get the child's styles



## taffy::tree::traits::LayoutPartialTree

*Trait*

Any type that implements [`LayoutPartialTree`] can be laid out using [Taffy's algorithms](crate::compute)

Note that this trait extends [`TraversePartialTree`] (not [`TraverseTree`]). Taffy's algorithm implementations have been designed such that they can be used for a laying out a single
node that only has access to it's immediate children.

**Methods:**

- `CoreContainerStyle`: The style type representing the core container styles that all containers should have
- `CustomIdent`: String type for representing "custom identifiers" (for example, named grid lines or areas)
- `get_core_container_style`: Get core style
- `resolve_calc_value`: Resolve calc value
- `set_unrounded_layout`: Set the node's unrounded layout
- `compute_child_layout`: Compute the specified node's size or full layout given the specified constraints



## taffy::tree::traits::PrintTree

*Trait*

Trait used by the `print_tree` method which prints a debug representation

As indicated by it's dependence on `TraverseTree`, it required full recursive access to the tree.

**Methods:**

- `get_debug_label`: Get a debug label for the node (typically the type of node: flexbox, grid, text, image, etc)
- `get_final_layout`: Get a reference to the node's final layout



## taffy::tree::traits::RoundTree

*Trait*

Trait used by the `round_layout` method which takes a tree of unrounded float-valued layouts and performs
rounding to snap the values to the pixel grid.

As indicated by it's dependence on `TraverseTree`, it required full recursive access to the tree.

**Methods:**

- `get_unrounded_layout`: Get the node's unrounded layout
- `set_final_layout`: Get a reference to the node's final layout



## taffy::tree::traits::TraversePartialTree

*Trait*

Taffy's abstraction for downward tree traversal.

However, this trait does *not* require access to any node's other than a single container node's immediate children unless you also intend to implement `TraverseTree`.

**Methods:**

- `ChildIter`: Type representing an iterator of the children of a node
- `child_ids`: Get the list of children IDs for the given node
- `child_count`: Get the number of children for the given node
- `get_child_id`: Get a specific child of a node, where the index represents the nth child



## taffy::tree::traits::TraverseTree

*Trait*

A marker trait which extends `TraversePartialTree`

Implementing this trait implies the additional guarantee that the child/children methods can be used to recurse
infinitely down the tree. Is required by the `RoundTree` and the `PrintTree` traits.



