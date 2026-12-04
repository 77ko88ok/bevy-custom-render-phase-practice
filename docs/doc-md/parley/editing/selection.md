**parley > editing > selection**

# Module: editing::selection

## Contents

**Structs**

- [`Selection`](#selection) - Defines a range within a text layout.

---

## parley::editing::selection::Selection

*Struct*

Defines a range within a text layout.

**Methods:**

- `fn new(anchor: Cursor, focus: Cursor) -> Self` - Creates a new selection from the given anchor and focus cursors.
- `fn from_byte_index<B>(layout: &Layout<B>, index: usize, affinity: Affinity) -> Self` - Creates a new collapsed selection from the given byte index and
- `fn from_point<B>(layout: &Layout<B>, x: f32, y: f32) -> Self` - Creates a new collapsed selection from the given point.
- `fn word_from_point<B>(layout: &Layout<B>, x: f32, y: f32) -> Self` - Creates a new selection bounding the word at the given coordinates.
- `fn line_from_point<B>(layout: &Layout<B>, x: f32, y: f32) -> Self` - Creates a new selection bounding the line at the given coordinates.
- `fn hard_line_from_point<B>(layout: &Layout<B>, x: f32, y: f32) -> Self` - Creates a new selection bounding the "logical" line at the given coordinates.
- `fn is_collapsed(self: &Self) -> bool` - Returns `true` if the anchor and focus of the selection are the same.
- `fn anchor(self: &Self) -> Cursor` - Returns the anchor of the selection.
- `fn focus(self: &Self) -> Cursor` - Returns the focus of the selection.
- `fn collapse(self: &Self) -> Self` - Returns a new collapsed selection at the position of the current
- `fn refresh<B>(self: &Self, layout: &Layout<B>) -> Self` - Returns a new selection that is guaranteed to be within the bounds of
- `fn text_range(self: &Self) -> Range<usize>` - Returns the underlying text range of the selection.
- `fn next_visual<B>(self: &Self, layout: &Layout<B>, extend: bool) -> Self` - Returns a new selection with the focus at the next cluster in visual
- `fn previous_visual<B>(self: &Self, layout: &Layout<B>, extend: bool) -> Self` - Returns a new selection with the focus at the previous cluster in visual
- `fn next_visual_word<B>(self: &Self, layout: &Layout<B>, extend: bool) -> Self` - Returns a new selection with the focus moved to the next word in visual
- `fn previous_visual_word<B>(self: &Self, layout: &Layout<B>, extend: bool) -> Self` - Returns a new selection with the focus moved to the previous word in
- `fn next_line<B>(self: &Self, layout: &Layout<B>, extend: bool) -> Self` - Returns a new selection with the focus moved to the next line. The
- `fn previous_line<B>(self: &Self, layout: &Layout<B>, extend: bool) -> Self` - Returns a new selection with the focus moved to the previous line. The
- `fn move_lines<B>(self: &Self, layout: &Layout<B>, delta: isize, extend: bool) -> Self` - Returns a new selection with the focus moved the specified number of
- `fn line_start<B>(self: &Self, layout: &Layout<B>, extend: bool) -> Self` - Returns a new selection with the focus moved to the start of the
- `fn hard_line_start<B>(self: &Self, layout: &Layout<B>, extend: bool) -> Self` - Returns a new selection with the focus moved to just after the previous hard line break.
- `fn line_end<B>(self: &Self, layout: &Layout<B>, extend: bool) -> Self` - Returns a new selection with the focus moved to the end of the
- `fn hard_line_end<B>(self: &Self, layout: &Layout<B>, extend: bool) -> Self` - Returns a new selection with the focus moved to just before the next hard line break.
- `fn extend_to_point<B>(self: &Self, layout: &Layout<B>, x: f32, y: f32) -> Self` - Returns a new selection with the focus extended to the given point.
- `fn shift_click_extension<B>(self: &Self, layout: &Layout<B>, x: f32, y: f32) -> Self` - Returns a new selection with the focus extended to the given point.
- `fn extend(self: &Self, focus: Cursor) -> Self` - Returns a new selection with the current anchor and the focus set to
- `fn geometry<B>(self: &Self, layout: &Layout<B>) -> Vec<(BoundingBox, usize)>` - Returns a vector containing the rectangles which represent the visual
- `fn geometry_with<B, impl FnMut(BoundingBox, usize)>(self: &Self, layout: &Layout<B>, f: impl Trait)` - Invokes `f` with the sequence of rectangles which represent the visual

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **From**
  - `fn from(value: Cursor) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



