**taffy > style > block**

# Module: style::block

## Contents

**Enums**

- [`TextAlign`](#textalign) - Used by block layout to implement the legacy behaviour of `<center>` and `<div align="left | right | center">`

**Traits**

- [`BlockContainerStyle`](#blockcontainerstyle) - The set of styles required for a Block layout container
- [`BlockItemStyle`](#blockitemstyle) - The set of styles required for a Block layout item (child of a Block container)

---

## taffy::style::block::BlockContainerStyle

*Trait*

The set of styles required for a Block layout container

**Methods:**

- `text_align`: Defines which row in the grid the item should start and end at
- `align_content`: How children of this block container are aligned in the block (cross) axis



## taffy::style::block::BlockItemStyle

*Trait*

The set of styles required for a Block layout item (child of a Block container)

**Methods:**

- `is_table`: Whether the item is a table. Table children are handled specially in block layout.



## taffy::style::block::TextAlign

*Enum*

Used by block layout to implement the legacy behaviour of `<center>` and `<div align="left | right | center">`

**Variants:**
- `Auto` - No special legacy text align behaviour.
- `LegacyLeft` - Corresponds to `-webkit-left` or `-moz-left` in browsers
- `LegacyRight` - Corresponds to `-webkit-right` or `-moz-right` in browsers
- `LegacyCenter` - Corresponds to `-webkit-center` or `-moz-center` in browsers

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



