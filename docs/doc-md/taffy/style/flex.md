**taffy > style > flex**

# Module: style::flex

## Contents

**Enums**

- [`FlexDirection`](#flexdirection) - The direction of the flexbox layout main axis.
- [`FlexWrap`](#flexwrap) - Controls whether flex items are forced onto one line or can wrap onto multiple lines.

**Traits**

- [`FlexboxContainerStyle`](#flexboxcontainerstyle) - The set of styles required for a Flexbox container
- [`FlexboxItemStyle`](#flexboxitemstyle) - The set of styles required for a Flexbox item (child of a Flexbox container)

---

## taffy::style::flex::FlexDirection

*Enum*

The direction of the flexbox layout main axis.

There are always two perpendicular layout axes: main (or primary) and cross (or secondary).
Adding items will cause them to be positioned adjacent to each other along the main axis.
By varying this value throughout your tree, you can create complex axis-aligned layouts.

Items are always aligned relative to the cross axis, and justified relative to the main axis.

The default behavior is [`FlexDirection::Row`].

[Specification](https://www.w3.org/TR/css-flexbox-1/#flex-direction-property)

**Variants:**
- `Row` - Defines +x as the main axis
- `Column` - Defines +y as the main axis
- `RowReverse` - Defines -x as the main axis
- `ColumnReverse` - Defines -y as the main axis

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



## taffy::style::flex::FlexWrap

*Enum*

Controls whether flex items are forced onto one line or can wrap onto multiple lines.

Defaults to [`FlexWrap::NoWrap`]

[Specification](https://www.w3.org/TR/css-flexbox-1/#flex-wrap-property)

**Variants:**
- `NoWrap` - Items will not wrap and stay on a single line
- `Wrap` - Items will wrap according to this item's [`FlexDirection`]
- `WrapReverse` - Items will wrap in the opposite direction to this item's [`FlexDirection`]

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



## taffy::style::flex::FlexboxContainerStyle

*Trait*

The set of styles required for a Flexbox container

**Methods:**

- `flex_direction`: Which direction does the main axis flow in?
- `flex_wrap`: Should elements wrap, or stay in a single line?
- `gap`: How large should the gaps between items in a grid or flex container be?
- `align_content`: How should content contained within this item be aligned in the cross/block axis
- `align_items`: How this node's children aligned in the cross/block axis?
- `justify_content`: How this node's children should be aligned in the inline axis



## taffy::style::flex::FlexboxItemStyle

*Trait*

The set of styles required for a Flexbox item (child of a Flexbox container)

**Methods:**

- `flex_basis`: Sets the initial main axis size of the item
- `flex_grow`: The relative rate at which this item grows when it is expanding to fill space
- `flex_shrink`: The relative rate at which this item shrinks when it is contracting to fit into space
- `align_self`: How this node should be aligned in the cross/block axis



