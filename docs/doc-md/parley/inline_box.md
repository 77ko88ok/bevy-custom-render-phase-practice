**parley > inline_box**

# Module: inline_box

## Contents

**Structs**

- [`InlineBox`](#inlinebox) - A box to be laid out inline with text

**Enums**

- [`InlineBoxKind`](#inlineboxkind) - Whether a box is in-flow (takes up space in the layout) or out-of-flow (e.g. absolutely positioned)

---

## parley::inline_box::InlineBox

*Struct*

A box to be laid out inline with text

**Fields:**
- `id: u64` - User-specified identifier for the box, which can be used by the user to determine which box in
- `kind: InlineBoxKind` - Whether the box is in-flow (takes up space in the layout) or out-of-flow (e.g. absolutely positioned or floated)
- `index: usize` - The byte offset into the underlying text string at which the box should be placed.
- `width: f32` - The width of the box in pixels
- `height: f32` - The height of the box in pixels

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## parley::inline_box::InlineBoxKind

*Enum*

Whether a box is in-flow (takes up space in the layout) or out-of-flow (e.g. absolutely positioned)
or custom-out-of-flow (line-breaking should yield control flow)

**Variants:**
- `InFlow` - `InFlow` boxes take up space in the layout and flow in line with text
- `OutOfFlow` - `OutOfFlow` boxes are assigned a position as if they were a zero-sized inline box, but
- `CustomOutOfFlow` - `CustomOutOfFlow` boxes also do not take up space in the layout, but they are not assigned a position

**Traits:** Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



