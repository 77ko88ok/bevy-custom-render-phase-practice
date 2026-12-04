**accesskit > Node**

# Module: Node

## Contents

**Functions**

- [`bounds`](#bounds) - The bounding box of this node, in the node's coordinate space.
- [`character_lengths`](#character_lengths) - For text runs, the length (non-inclusive) of each character
- [`children`](#children)
- [`keyboard_shortcut`](#keyboard_shortcut) - A keystroke or sequence of keystrokes, complete with any required
- [`label`](#label) - The label of a control that can have a label. If the label is specified
- [`labelled_by`](#labelled_by)
- [`size_of_set`](#size_of_set) - For containers like [`Role::ListBox`], specifies the total number of items.
- [`text_direction`](#text_direction)
- [`transform`](#transform) - An affine transform to apply to any coordinates within this node
- [`tree_id`](#tree_id) - The tree that this node grafts. When set, this node acts as a graft
- [`value`](#value)

---

## accesskit::Node::bounds

*Function*

The bounding box of this node, in the node's coordinate space.
This property does not affect the coordinate space of either this node
or its descendants; only the [`transform`] property affects that.
This, along with the recommendation that most nodes should have
a [`transform`] of `None`, implies that the `bounds` property
of most nodes should be in the coordinate space of the nearest ancestor
with a non-`None` [`transform`], or if there is no such ancestor,
the tree's container (e.g. window).

[`transform`]: Node::transform

```rust
fn bounds(self: &Self) -> Option<Rect>
```



## accesskit::Node::character_lengths

*Function*

For text runs, the length (non-inclusive) of each character
in UTF-8 code units (bytes). The sum of these lengths must equal
the length of [`value`], also in bytes.

A character is defined as the smallest unit of text that
can be selected. This isn't necessarily a single Unicode
scalar value (code point). This is why AccessKit can't compute
the lengths of the characters from the text itself; this information
must be provided by the text editing implementation.

If this node is the last text run in a line that ends with a hard
line break, that line break should be included at the end of this
node's value as either a CRLF or LF; in both cases, the line break
should be counted as a single character for the sake of this slice.
When the caret is at the end of such a line, the focus of the text
selection should be on the line break, not after it.

[`value`]: Node::value

```rust
fn character_lengths(self: &Self) -> &[u8]
```



## accesskit::Node::children

*Function*

```rust
fn children(self: &Self) -> &[NodeId]
```



## accesskit::Node::keyboard_shortcut

*Function*

A keystroke or sequence of keystrokes, complete with any required
modifiers(s), that will perform this node's default action.
The value of this property should be in a human-friendly format.

```rust
fn keyboard_shortcut(self: &Self) -> Option<&str>
```



## accesskit::Node::label

*Function*

The label of a control that can have a label. If the label is specified
via the [`Node::labelled_by`] relation, this doesn't need to be set.
Note that the text content of a node with the [`Role::Label`] role
should be provided via [`Node::value`], not this property.

```rust
fn label(self: &Self) -> Option<&str>
```



## accesskit::Node::labelled_by

*Function*

```rust
fn labelled_by(self: &Self) -> &[NodeId]
```



## accesskit::Node::size_of_set

*Function*

For containers like [`Role::ListBox`], specifies the total number of items.

```rust
fn size_of_set(self: &Self) -> Option<usize>
```



## accesskit::Node::text_direction

*Function*

```rust
fn text_direction(self: &Self) -> Option<TextDirection>
```



## accesskit::Node::transform

*Function*

An affine transform to apply to any coordinates within this node
and its descendants, including the [`bounds`] property of this node.
The combined transforms of this node and its ancestors define
the coordinate space of this node. /// This should be `None` if
it would be set to the identity transform, which should be the case
for most nodes.

AccessKit expects the final transformed coordinates to be relative
to the origin of the tree's container (e.g. window), in physical
pixels, with the y coordinate being top-down.

[`bounds`]: Node::bounds

```rust
fn transform(self: &Self) -> Option<&Affine>
```



## accesskit::Node::tree_id

*Function*

The tree that this node grafts. When set, this node acts as a graft
point, and its child is the root of the specified subtree.

A graft node must be created before its subtree is pushed.

Removing a graft node or clearing this property removes its subtree,
unless a new graft node is provided in the same update.

```rust
fn tree_id(self: &Self) -> Option<TreeId>
```



## accesskit::Node::value

*Function*

```rust
fn value(self: &Self) -> Option<&str>
```



