**taffy > style**

# Module: style

## Contents

**Structs**

- [`Contain`](#contain) - The layout-affecting parts of the CSS `contain` property.
- [`Style`](#style) - A typed representation of the CSS style information for a single node.

**Enums**

- [`BoxGenerationMode`](#boxgenerationmode) - An abstracted version of the CSS `display` property where any value other than "none" is represented by "normal"
- [`BoxSizing`](#boxsizing) - Specifies whether size styles for this node are assigned to the node's "content box" or "border box"
- [`Direction`](#direction) - Sets the direction of text, table and grid columns, and horizontal overflow.
- [`Display`](#display) - Sets the layout used for the children of this node
- [`Overflow`](#overflow) - How children overflowing their container should affect layout
- [`Position`](#position) - The positioning strategy for this item.

**Traits**

- [`CheapCloneStr`](#cheapclonestr) - Trait that represents a cheaply clonable string. If you're unsure what to use here
- [`CoreStyle`](#corestyle) - The core set of styles that are shared between all CSS layout nodes

---

## taffy::style::BoxGenerationMode

*Enum*

An abstracted version of the CSS `display` property where any value other than "none" is represented by "normal"
See: <https://www.w3.org/TR/css-display-3/#box-generation>

**Variants:**
- `Normal` - The node generates a box in the regular way
- `None` - The node and it's descendants generate no boxes (they are hidden)

**Methods:**


**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## taffy::style::BoxSizing

*Enum*

Specifies whether size styles for this node are assigned to the node's "content box" or "border box"

- The "content box" is the node's inner size excluding padding, border and margin
- The "border box" is the node's outer size including padding and border (but still excluding margin)

This property modifies the application of the following styles:

  - `size`
  - `min_size`
  - `max_size`
  - `flex_basis`

See <https://developer.mozilla.org/en-US/docs/Web/CSS/box-sizing>

**Variants:**
- `BorderBox` - Size styles such size, min_size, max_size specify the box's "border box" (the size excluding margin but including padding/border)
- `ContentBox` - Size styles such size, min_size, max_size specify the box's "content box" (the size excluding padding/border/margin)

**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## taffy::style::CheapCloneStr

*Trait*

Trait that represents a cheaply clonable string. If you're unsure what to use here
consider `Arc<str>` or `string_cache::Atom`.



## taffy::style::Contain

*Struct*

The layout-affecting parts of the CSS `contain` property.

Containment limits the ways in which a box's contents can affect layout outside of the box
(and vice versa). Taffy implements the layout-relevant containment types:

  - [`Contain::LAYOUT`]: the box establishes an independent formatting context, and is treated
    as having no baseline for baseline-alignment purposes (layout containment).
  - [`Contain::PAINT`]: the box establishes an independent formatting context. Paint
    containment's other effects (clipping, containing absolutely-positioned descendants,
    stacking context) are outside of Taffy's scope.

The `style` containment type has no effect on layout and is therefore not represented
(it is accepted and ignored when parsing). Size and inline-size containment are not
currently implemented.

<https://developer.mozilla.org/en-US/docs/Web/CSS/contain>

**Tuple Struct**: `()`

**Methods:**

- `fn contains(self: Self, other: Contain) -> bool` - Returns whether `self` contains all of the containment types in `other`
- `fn intersects(self: Self, other: Contain) -> bool` - Returns whether `self` contains any of the containment types in `other`
- `fn union(self: Self, other: Contain) -> Contain` - Returns the union of the containment types in `self` and `other`
- `fn establishes_independent_formatting_context(self: Self) -> bool` - Whether this containment causes the box to establish an independent formatting context
- `fn suppresses_baseline(self: Self) -> bool` - Whether this containment suppresses the box's baseline for baseline-alignment purposes
- `fn contains_scrollable_overflow(self: Self) -> bool` - Whether this containment prevents the box's overflowing content from contributing to an

**Traits:** Eq, Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **BitOr**
  - `fn bitor(self: Self, rhs: Contain) -> Contain`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: Contain)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## taffy::style::CoreStyle

*Trait*

The core set of styles that are shared between all CSS layout nodes

Note that all methods come with a default implementation which simply returns the default value for that style property
but this is a just a convenience to save on boilerplate for styles that your implementation doesn't support. You will need
to override the default implementation for each style property that your style type actually supports.

**Methods:**

- `CustomIdent`: The type of custom identifiers used to identify named grid lines and areas
- `box_generation_mode`: Which box generation mode should be used
- `is_block`: Is block layout?
- `is_compressible_replaced`: Is it a compressible replaced element?
- `box_sizing`: Which box do size styles apply to
- `direction`: The direction of text, table and grid columns, and horizontal overflow.
- `overflow`: How children overflowing their container should affect layout
- `scrollbar_width`: How much space (in points) should be reserved for the scrollbars of `Overflow::Scroll` and `Overflow::Auto` nodes.
- `position`: What should the `position` value of this struct use as a base offset?
- `inset`: How should the position of this element be tweaked relative to the layout defined?
- `size`: Sets the initial size of the item
- `min_size`: Controls the minimum size of the item
- `max_size`: Controls the maximum size of the item
- `aspect_ratio`: Sets the preferred aspect ratio for the item
- `margin`: How large should the margin be on each side?
- `padding`: How large should the padding be on each side?
- `border`: How large should the border be on each side?
- `contain`: The layout-affecting parts of the CSS `contain` property that apply to this node



## taffy::style::Direction

*Enum*

Sets the direction of text, table and grid columns, and horizontal overflow.
<https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/direction>

**Variants:**
- `Ltr` - Left-to-right
- `Rtl` - Right-to-left

**Traits:** Eq, Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## taffy::style::Display

*Enum*

Sets the layout used for the children of this node

The default values depends on on which feature flags are enabled. The order of precedence is: Flex, Grid, Block, None.

**Variants:**
- `Block` - The children will follow the block layout algorithm
- `FlowRoot` - The children will follow the block layout algorithm and establish a new block formatting context
- `Flex` - The children will follow the flexbox layout algorithm
- `Grid` - The children will follow the CSS Grid layout algorithm
- `None` - The node is hidden, and it's children will also be hidden

**Methods:**


**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## taffy::style::Overflow

*Enum*

How children overflowing their container should affect layout

In CSS the primary effect of this property is to control whether contents of a parent container that overflow that container should
be displayed anyway, be clipped, or trigger the container to become a scroll container. However it also has secondary effects on layout,
the main ones being:

  - The automatic minimum size Flexbox/CSS Grid items with non-`Visible` overflow is `0` rather than being content based
  - `Overflow::Scroll` nodes have space in the layout reserved for a scrollbar (width controlled by the `scrollbar_width` property)

In Taffy, we only implement the layout related secondary effects as we are not concerned with drawing/painting. The amount of space reserved for
a scrollbar is controlled by the `scrollbar_width` property. If this is `0` then `Scroll` behaves identically to `Hidden`.

<https://developer.mozilla.org/en-US/docs/Web/CSS/overflow>

**Variants:**
- `Visible` - The automatic minimum size of this node as a flexbox/grid item should be based on the size of its content.
- `Clip` - The automatic minimum size of this node as a flexbox/grid item should be based on the size of its content.
- `Hidden` - The automatic minimum size of this node as a flexbox/grid item should be `0`.
- `Scroll` - The automatic minimum size of this node as a flexbox/grid item should be `0`. Additionally, space should be reserved

**Methods:**

- `fn is_scroll_container(self: Self) -> bool` - Returns true for overflow modes that contain their contents (`Overflow::Hidden`, `Overflow::Scroll`, `Overflow::Auto`)

**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## taffy::style::Position

*Enum*

The positioning strategy for this item.

This controls both how the origin is determined for the [`Style::position`] field,
and whether or not the item will be controlled by flexbox's layout algorithm.

WARNING: this enum follows the behavior of [CSS's `position` property](https://developer.mozilla.org/en-US/docs/Web/CSS/position),
which can be unintuitive.

[`Position::Relative`] is the default value, in contrast to the default behavior in CSS.

**Variants:**
- `Relative` - The offset is computed relative to the final position given by the layout algorithm.
- `Absolute` - The offset is computed relative to this item's closest positioned ancestor, if any.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## taffy::style::Style

*Struct*

A typed representation of the CSS style information for a single node.

The most important idea in flexbox is the notion of a "main" and "cross" axis, which are always perpendicular to each other.
The orientation of these axes are controlled via the [`FlexDirection`] field of this struct.

This struct follows the [CSS equivalent](https://developer.mozilla.org/en-US/docs/Web/CSS/CSS_Flexible_Box_Layout/Basic_Concepts_of_Flexbox) directly;
information about the behavior on the web should transfer directly.

Detailed information about the exact behavior of each of these fields
can be found on [MDN](https://developer.mozilla.org/en-US/docs/Web/CSS) by searching for the field name.
The distinction between margin, padding and border is explained well in
this [introduction to the box model](https://developer.mozilla.org/en-US/docs/Web/CSS/CSS_Box_Model/Introduction_to_the_CSS_box_model).

If the behavior does not match the flexbox layout algorithm on the web, please file a bug!

**Generic Parameters:**
- S

**Fields:**
- `dummy: core::marker::PhantomData<S>` - This is a dummy field which is necessary to make Taffy compile with the `grid` feature disabled
- `display: Display` - What layout strategy should be used?
- `item_is_table: bool` - Whether a child is display:table or not. This affects children of block layouts.
- `item_is_replaced: bool` - Is it a replaced element like an image or form field?
- `box_sizing: BoxSizing` - Should size styles apply to the content box or the border box of the node
- `direction: Direction` - Sets the direction of text, table and grid columns, and horizontal overflow.
- `overflow: crate::geometry::Point<Overflow>` - How children overflowing their container should affect layout
- `scrollbar_width: f32` - How much space (in points) should be reserved for the scrollbars of `Overflow::Scroll` and `Overflow::Auto` nodes.
- `contain: Contain` - The layout-affecting parts of the CSS `contain` property
- `position: Position` - What should the `position` value of this struct use as a base offset?
- `inset: crate::geometry::Rect<LengthPercentageAuto>` - How should the position of this element be tweaked relative to the layout defined?
- `size: crate::geometry::Size<Dimension>` - Sets the initial size of the item
- `min_size: crate::geometry::Size<LengthPercentageAuto>` - Controls the minimum size of the item
- `max_size: crate::geometry::Size<LengthPercentageAuto>` - Controls the maximum size of the item
- `aspect_ratio: Option<f32>` - Sets the preferred aspect ratio for the item
- `margin: crate::geometry::Rect<LengthPercentageAuto>` - How large should the margin be on each side?
- `padding: crate::geometry::Rect<LengthPercentage>` - How large should the padding be on each side?
- `border: crate::geometry::Rect<LengthPercentage>` - How large should the border be on each side?
- `align_items: Option<AlignItems>` - How this node's children aligned in the cross/block axis?
- `align_self: Option<AlignSelf>` - How this node should be aligned in the cross/block axis
- `justify_items: Option<AlignItems>` - How this node's children should be aligned in the inline axis
- `justify_self: Option<AlignSelf>` - How this node should be aligned in the inline axis
- `align_content: Option<AlignContent>` - How should content contained within this item be aligned in the cross/block axis
- `justify_content: Option<JustifyContent>` - How should content contained within this item be aligned in the main/inline axis
- `gap: crate::geometry::Size<LengthPercentage>` - How large should the gaps between items in a grid or flex container be?
- `text_align: TextAlign` - How items elements should aligned in the inline axis
- `flex_direction: FlexDirection` - Which direction does the main axis flow in?
- `flex_wrap: FlexWrap` - Should elements wrap, or stay in a single line?
- `flex_basis: Dimension` - Sets the initial main axis size of the item
- `flex_grow: f32` - The relative rate at which this item grows when it is expanding to fill space
- `flex_shrink: f32` - The relative rate at which this item shrinks when it is contracting to fit into space
- `grid_template_rows: std::vec::Vec<GridTemplateComponent<S>>` - Defines the track sizing functions (heights) of the grid rows
- `grid_template_columns: std::vec::Vec<GridTemplateComponent<S>>` - Defines the track sizing functions (widths) of the grid columns
- `grid_auto_rows: std::vec::Vec<TrackSizingFunction>` - Defines the size of implicitly created rows
- `grid_auto_columns: std::vec::Vec<TrackSizingFunction>` - Defined the size of implicitly created columns
- `grid_auto_flow: GridAutoFlow` - Controls how items get placed into the grid for auto-placed items
- `grid_template_areas: Option<GridTemplateAreas<S>>` - Defines the rectangular grid areas
- `grid_template_column_names: std::vec::Vec<std::vec::Vec<S>>` - The named lines between the columns
- `grid_template_row_names: std::vec::Vec<std::vec::Vec<S>>` - The named lines between the rows
- `grid_row: crate::geometry::Line<GridPlacement<S>>` - Defines which row in the grid the item should start and end at
- `grid_column: crate::geometry::Line<GridPlacement<S>>` - Defines which column in the grid the item should start and end at

**Methods:**


**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **BlockContainerStyle**
  - `fn text_align(self: &Self) -> TextAlign`
  - `fn align_content(self: &Self) -> Option<AlignContent>`
- **CoreStyle**
  - `fn box_generation_mode(self: &Self) -> BoxGenerationMode`
  - `fn is_block(self: &Self) -> bool`
  - `fn is_compressible_replaced(self: &Self) -> bool`
  - `fn box_sizing(self: &Self) -> BoxSizing`
  - `fn direction(self: &Self) -> Direction`
  - `fn overflow(self: &Self) -> Point<Overflow>`
  - `fn scrollbar_width(self: &Self) -> f32`
  - `fn position(self: &Self) -> Position`
  - `fn inset(self: &Self) -> Rect<LengthPercentageAuto>`
  - `fn size(self: &Self) -> Size<Dimension>`
  - `fn min_size(self: &Self) -> Size<LengthPercentageAuto>`
  - `fn max_size(self: &Self) -> Size<LengthPercentageAuto>`
  - `fn aspect_ratio(self: &Self) -> Option<f32>`
  - `fn margin(self: &Self) -> Rect<LengthPercentageAuto>`
  - `fn padding(self: &Self) -> Rect<LengthPercentage>`
  - `fn border(self: &Self) -> Rect<LengthPercentage>`
  - `fn contain(self: &Self) -> Contain`
- **FlexboxContainerStyle**
  - `fn flex_direction(self: &Self) -> FlexDirection`
  - `fn flex_wrap(self: &Self) -> FlexWrap`
  - `fn gap(self: &Self) -> Size<LengthPercentage>`
  - `fn align_content(self: &Self) -> Option<AlignContent>`
  - `fn align_items(self: &Self) -> Option<AlignItems>`
  - `fn justify_content(self: &Self) -> Option<JustifyContent>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **FlexboxItemStyle**
  - `fn flex_basis(self: &Self) -> Dimension`
  - `fn flex_grow(self: &Self) -> f32`
  - `fn flex_shrink(self: &Self) -> f32`
  - `fn align_self(self: &Self) -> Option<AlignSelf>`
- **GridItemStyle**
  - `fn grid_row(self: &Self) -> Line<GridPlacement<S>>`
  - `fn grid_column(self: &Self) -> Line<GridPlacement<S>>`
  - `fn align_self(self: &Self) -> Option<AlignSelf>`
  - `fn justify_self(self: &Self) -> Option<AlignSelf>`
- **Default**
  - `fn default() -> Self`
- **BlockItemStyle**
  - `fn is_table(self: &Self) -> bool`
- **GridContainerStyle**
  - `fn grid_template_rows(self: &Self) -> Option<<Self as >::TemplateTrackList>`
  - `fn grid_template_columns(self: &Self) -> Option<<Self as >::TemplateTrackList>`
  - `fn grid_auto_rows(self: &Self) -> <Self as >::AutoTrackList`
  - `fn grid_auto_columns(self: &Self) -> <Self as >::AutoTrackList`
  - `fn grid_auto_flow(self: &Self) -> GridAutoFlow`
  - `fn gap(self: &Self) -> Size<LengthPercentage>`
  - `fn align_content(self: &Self) -> Option<AlignContent>`
  - `fn justify_content(self: &Self) -> Option<JustifyContent>`
  - `fn align_items(self: &Self) -> Option<AlignItems>`
  - `fn justify_items(self: &Self) -> Option<AlignItems>`
  - `fn grid_template_areas(self: &Self) -> Option<<Self as >::GridTemplateAreas>`
  - `fn grid_template_area_row_count(self: &Self) -> u16`
  - `fn grid_template_area_column_count(self: &Self) -> u16`
  - `fn grid_template_column_names(self: &Self) -> Option<<Self as >::TemplateLineNames>`
  - `fn grid_template_row_names(self: &Self) -> Option<<Self as >::TemplateLineNames>`



