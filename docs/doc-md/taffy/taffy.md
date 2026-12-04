**taffy**

# Module: taffy

## Contents

**Modules**

- [`compute`](#compute) - Low-level access to the layout algorithms themselves. For a higher-level API, see the [`TaffyTree`](crate::TaffyTree) struct.
- [`geometry`](#geometry) - Geometric primitives useful for layout
- [`prelude`](#prelude) - Commonly used types
- [`style`](#style) - A typed representation of [CSS style properties](https://css-tricks.com/snippets/css/a-guide-to-flexbox/) in Rust. Used as input to layout computation.
- [`style_helpers`](#style_helpers) - Helper functions which it make it easier to create instances of types in the `style` and `geometry` modules.
- [`tree`](#tree) - Contains both a high-level interface to Taffy using a ready-made node tree, and a set of traits for defining custom node trees.
- [`util`](#util) - Helpful misc. utilities such as a function to debug print a tree

---

## Module: compute

Low-level access to the layout algorithms themselves. For a higher-level API, see the [`TaffyTree`](crate::TaffyTree) struct.

### Layout functions

The layout functions all take an [`&mut impl LayoutPartialTree`](crate::LayoutPartialTree) parameter, which represents a single container node and it's direct children.

| Function                          | Purpose                                                                                                                                                                                            |
| ---                               | ---                                                                                                                                                                                                |
| [`compute_flexbox_layout`]        | Layout a Flexbox container and it's direct children                                                                                                                                                |
| [`compute_grid_layout`]           | Layout a CSS Grid container and it's direct children                                                                                                                                               |
| [`compute_block_layout`]          | Layout a Block container and it's direct children                                                                                                                                                  |
| [`compute_leaf_layout`]           | Applies common properties like padding/border/aspect-ratio to a node before deferring to a passed closure to determine it's size. Can be applied to nodes like text or image nodes.                |
| [`compute_root_layout`]           | Layout the root node of a tree (regardless of it's layout mode). This function is typically called once to begin a layout run.                                                                     |                                                                      |
| [`compute_hidden_layout`]         | Mark a node as hidden during layout (like `Display::None`)                                                                                                                                         |
| [`compute_cached_layout`]         | Attempts to find a cached layout for the specified node and layout inputs. Uses the provided closure to compute the layout (and then stores the result in the cache) if no cached layout is found. |

### Other functions

| Function                          | Requires                                                                                                                                                                                           | Purpose                                                              |
| ---                               | ---                                                                                                                                                                                                | ---                                                                  |
| [`round_layout`]                  | [`RoundTree`]                                                                                                                                                                                      | Round a tree of float-valued layouts to integer pixels               |
| [`print_tree`](crate::print_tree) | [`PrintTree`](crate::PrintTree)                                                                                                                                                                    | Print a debug representation of a node tree and it's computed layout |




## Module: geometry

Geometric primitives useful for layout



## Module: prelude

Commonly used types



## Module: style

A typed representation of [CSS style properties](https://css-tricks.com/snippets/css/a-guide-to-flexbox/) in Rust. Used as input to layout computation.



## Module: style_helpers

Helper functions which it make it easier to create instances of types in the `style` and `geometry` modules.



## Module: tree

Contains both a high-level interface to Taffy using a ready-made node tree, and a set of traits for defining custom node trees.

- For documentation on the high-level API, see the [`TaffyTree`] struct.
- For documentation on the low-level trait-based API, see the [`traits`] module.



## Module: util

Helpful misc. utilities such as a function to debug print a tree



