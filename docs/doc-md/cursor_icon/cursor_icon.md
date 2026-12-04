**cursor_icon**

# Module: cursor_icon

## Contents

**Structs**

- [`ParseError`](#parseerror) - An error which could be returned when parsing [`CursorIcon`].

**Enums**

- [`CursorIcon`](#cursoricon) - Describes the appearance of the (usually mouse) cursor icon.

---

## cursor_icon::CursorIcon

*Enum*

Describes the appearance of the (usually mouse) cursor icon.

The names are taken from the CSS W3C specification:
<https://www.w3.org/TR/css-ui-3/#cursor>

# Examples

```
use cursor_icon::CursorIcon;

// Get the cursor icon for the default cursor.
let cursor_icon = CursorIcon::Default;
```

**Variants:**
- `Default` - The platform-dependent default cursor. Often rendered as arrow.
- `ContextMenu` - A context menu is available for the object under the cursor. Often
- `Help` - Help is available for the object under the cursor. Often rendered as a
- `Pointer` - The cursor is a pointer that indicates a link. Often rendered as the
- `Progress` - A progress indicator. The program is performing some processing, but is
- `Wait` - Indicates that the program is busy and the user should wait. Often
- `Cell` - Indicates that a cell or set of cells may be selected. Often rendered as
- `Crosshair` - A simple crosshair (e.g., short line segments resembling a "+" sign).
- `Text` - Indicates text that may be selected. Often rendered as an I-beam.
- `VerticalText` - Indicates vertical-text that may be selected. Often rendered as a
- `Alias` - Indicates an alias of/shortcut to something is to be created. Often
- `Copy` - Indicates something is to be copied. Often rendered as an arrow with a
- `Move` - Indicates something is to be moved.
- `NoDrop` - Indicates that the dragged item cannot be dropped at the current cursor
- `NotAllowed` - Indicates that the requested action will not be carried out. Often
- `Grab` - Indicates that something can be grabbed (dragged to be moved). Often
- `Grabbing` - Indicates that something is being grabbed (dragged to be moved). Often
- `EResize` - The east border to be moved.
- `NResize` - The north border to be moved.
- `NeResize` - The north-east corner to be moved.
- `NwResize` - The north-west corner to be moved.
- `SResize` - The south border to be moved.
- `SeResize` - The south-east corner to be moved.
- `SwResize` - The south-west corner to be moved.
- `WResize` - The west border to be moved.
- `EwResize` - The east and west borders to be moved.
- `NsResize` - The south and north borders to be moved.
- `NeswResize` - The north-east and south-west corners to be moved.
- `NwseResize` - The north-west and south-east corners to be moved.
- `ColResize` - Indicates that the item/column can be resized horizontally. Often
- `RowResize` - Indicates that the item/row can be resized vertically. Often rendered as
- `AllScroll` - Indicates that the something can be scrolled in any direction. Often
- `ZoomIn` - Indicates that something can be zoomed in. Often rendered as a
- `ZoomOut` - Indicates that something can be zoomed in. Often rendered as a
- `DndAsk` - Indicates that the user will select the action that will be carried out.
- `AllResize` - Indicates that something can be moved or resized in any direction.

**Methods:**

- `fn name(self: &Self) -> &'static str` - The name of the cursor icon as defined in the w3c standard.
- `fn alt_names(self: &Self) -> &[&'static str]` - A list of alternative names for the cursor icon as commonly found in

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Default**
  - `fn default() -> Self`
- **FromStr**
  - `fn from_str(name: &str) -> Result<Self, <Self as >::Err>` - Parse a string slice into [`CursorIcon`].
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## cursor_icon::ParseError

*Struct*

An error which could be returned when parsing [`CursorIcon`].

This occurs when the [`FromStr`] implementation of [`CursorIcon`] fails.

[`FromStr`]: core::str::FromStr

**Traits:** Eq, Error

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



