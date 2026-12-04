**taffy > tree > layout**

# Module: tree::layout

## Contents

**Structs**

- [`Baselines`](#baselines) - The first and last baselines of a node in the horizontal axis (i.e. baselines for horizontal text,
- [`CollapsibleMarginSet`](#collapsiblemarginset) - A set of margins that are available for collapsing with for block layout's margin collapsing
- [`Layout`](#layout) - The final result of a layout algorithm for a single node.
- [`LayoutInput`](#layoutinput) - A struct containing the inputs constraints/hints for laying out a node, which are passed in by the parent
- [`LayoutOutput`](#layoutoutput) - A struct containing the result of laying a single node, which is returned up to the parent node

**Enums**

- [`RequestedAxis`](#requestedaxis) - An axis that layout algorithms can be requested to compute a size for
- [`RunMode`](#runmode) - Whether we are performing a full layout, or we merely need to size the node
- [`SizingMode`](#sizingmode) - Whether styles should be taken into account when computing size

---

## taffy::tree::layout::Baselines

*Struct*

The first and last baselines of a node in the horizontal axis (i.e. baselines for horizontal text,
measured as an offset from the top edge of the node's border box).

A baseline is the line on which text sits. See <https://www.w3.org/TR/css-writing-modes-3/#intro-baselines>
for details.

**Fields:**
- `first: Option<f32>` - The first baseline of the node, if any
- `last: Option<f32>` - The last baseline of the node, if any

**Methods:**

- `fn from_first(first: Option<f32>) -> Self` - Create a `Baselines` from just a first baseline

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## taffy::tree::layout::CollapsibleMarginSet

*Struct*

A set of margins that are available for collapsing with for block layout's margin collapsing

**Methods:**

- `fn from_margin(margin: f32) -> Self` - Create a set from a single margin
- `fn collapse_with_margin(self: Self, margin: f32) -> Self` - Collapse a single margin with this set
- `fn collapse_with_set(self: Self, other: CollapsibleMarginSet) -> Self` - Collapse another margin set with this set
- `fn resolve(self: &Self) -> f32` - Resolve the resultant margin from this set once all collapsible margins

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## taffy::tree::layout::Layout

*Struct*

The final result of a layout algorithm for a single node.

**Fields:**
- `order: u32` - The relative ordering of the node
- `location: crate::geometry::Point<f32>` - The top-left corner of the node
- `size: crate::geometry::Size<f32>` - The width and height of the node
- `scrollable_overflow_rect: crate::geometry::Rect<f32>` - The scrollable overflow rectangle of the node: the axis-aligned rectangle containing the
- `scrollbar_size: crate::geometry::Size<f32>` - The size of the scrollbars in each dimension. If there is no scrollbar then the size will be zero.
- `border: crate::geometry::Rect<f32>` - The size of the borders of the node
- `padding: crate::geometry::Rect<f32>` - The size of the padding of the node
- `margin: crate::geometry::Rect<f32>` - The size of the margin of the node

**Methods:**

- `fn new() -> Self` - Creates a new zero-[`Layout`].
- `fn with_order(order: u32) -> Self` - Creates a new zero-[`Layout`] with the supplied `order` value.
- `fn content_box_width(self: &Self) -> f32` - Get the width of the node's content box
- `fn content_box_height(self: &Self) -> f32` - Get the height of the node's content box
- `fn content_box_size(self: &Self) -> Size<f32>` - Get the size of the node's content box
- `fn content_box_x(self: &Self) -> f32` - Get x offset of the node's content box relative to it's parent's border box
- `fn content_box_y(self: &Self) -> f32` - Get x offset of the node's content box relative to it's parent's border box
- `fn scroll_width(self: &Self) -> f32` - Return the maximum horizontal scroll offset of the node.
- `fn scroll_height(self: &Self) -> f32` - Return the maximum vertical scroll offset of the node.

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## taffy::tree::layout::LayoutInput

*Struct*

A struct containing the inputs constraints/hints for laying out a node, which are passed in by the parent

**Fields:**
- `run_mode: RunMode` - Whether we only need to know the Node's size, or whether we need to perform a full layout
- `sizing_mode: SizingMode` - Whether a Node's style sizes should be taken into account or ignored
- `axis: RequestedAxis` - Which axis we need the size of
- `known_dimensions: crate::geometry::Size<Option<f32>>` - Known dimensions represent dimensions (width/height) which should be taken as fixed when performing layout.
- `known_dimensions_are_definite: crate::geometry::Size<bool>` - Whether each known dimension should be treated as a *definite* size when laying out the node's
- `parent_size: crate::geometry::Size<Option<f32>>` - Parent size dimensions are intended to be used for percentage resolution.
- `available_space: crate::geometry::Size<crate::style::AvailableSpace>` - Available space represents an amount of space to layout into, and is used as a soft constraint
- `vertical_margins_are_collapsible: crate::geometry::Line<bool>` - Specific to CSS Block layout. Used for correctly computing margin collapsing. You probably want to set this to `Line::FALSE`.

**Methods:**


**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## taffy::tree::layout::LayoutOutput

*Struct*

A struct containing the result of laying a single node, which is returned up to the parent node

A baseline is the line on which text sits. Your node likely has a baseline if it is a text node, or contains
children that may be text nodes. See <https://www.w3.org/TR/css-writing-modes-3/#intro-baselines> for details.
If your node does not have a baseline (or you are unsure how to compute it), then simply return `Baselines::NONE`
for the baselines field

**Fields:**
- `size: crate::geometry::Size<f32>` - The size of the node
- `scrollable_overflow_rect: crate::geometry::Rect<f32>` - The scrollable overflow rectangle of the node's content
- `baselines: Baselines` - The first and last baselines of the node in the horizontal axis, if any
- `top_margin: CollapsibleMarginSet` - Top margin that can be collapsed with. This is used for CSS block layout and can be set to
- `bottom_margin: CollapsibleMarginSet` - Bottom margin that can be collapsed with. This is used for CSS block layout and can be set to
- `margins_can_collapse_through: bool` - Whether margins can be collapsed through this node. This is used for CSS block layout and can

**Methods:**

- `fn from_sizes_and_baselines(size: Size<f32>, scrollable_overflow_rect: Rect<f32>, baselines: Baselines) -> Self` - Constructor to create a `LayoutOutput` from just the size, scrollable overflow rectangle and baselines
- `fn from_sizes(size: Size<f32>, scrollable_overflow_rect: Rect<f32>) -> Self` - Construct a `LayoutOutput` from just the container size and scrollable overflow rectangle
- `fn from_outer_size(size: Size<f32>) -> Self` - Construct a `LayoutOutput` from just the container's size.

**Traits:** Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## taffy::tree::layout::RequestedAxis

*Enum*

An axis that layout algorithms can be requested to compute a size for

**Variants:**
- `Horizontal` - The horizontal axis
- `Vertical` - The vertical axis
- `Both` - Both axes

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(value: AbsoluteAxis) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## taffy::tree::layout::RunMode

*Enum*

Whether we are performing a full layout, or we merely need to size the node

**Variants:**
- `PerformLayout` - A full layout for this node and all children should be computed
- `ComputeSize` - The layout algorithm should be executed such that an accurate container size for the node can be determined.
- `PerformHiddenLayout` - This node should have a null layout set as it has been hidden (i.e. using `Display::None`)

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## taffy::tree::layout::SizingMode

*Enum*

Whether styles should be taken into account when computing size

**Variants:**
- `ContentSize` - Only content contributions should be taken into account
- `InherentSize` - Inherent size styles should be taken into account in addition to content contributions

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



