**parley > editing > editor**

# Module: editing::editor

## Contents

**Structs**

- [`Generation`](#generation) - Opaque representation of a generation.
- [`PlainEditor`](#plaineditor) - Basic plain text editor with a single style applied to the entire text.
- [`PlainEditorDriver`](#plaineditordriver) - A short-lived wrapper around [`PlainEditor`].
- [`SplitString`](#splitstring) - A string which is potentially discontiguous in memory.

---

## parley::editing::editor::Generation

*Struct*

Opaque representation of a generation.

Obtained from [`PlainEditor::generation`].

**Tuple Struct**: `()`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## parley::editing::editor::PlainEditor

*Struct*

Basic plain text editor with a single style applied to the entire text.

Internally, this is a wrapper around a string buffer and its corresponding [`Layout`],
which is kept up-to-date as needed.
This layout is invalidated by a number.

**Generic Parameters:**
- T

**Methods:**

- `fn driver<'drv>(self: &'drv  mut Self, font_cx: &'drv  mut FontContext, layout_cx: &'drv  mut LayoutContext<T>) -> PlainEditorDriver<'drv, T>` - Run a series of [`PlainEditorDriver`] methods.
- `fn raw_selection(self: &Self) -> &Selection` - Borrow the current selection. The indices returned by functions
- `fn raw_compose(self: &Self) -> &Option<Range<usize>>` - Borrow the current IME preedit range, if any. These indices refer
- `fn selected_text(self: &Self) -> Option<&str>` - If the current selection is not collapsed, returns the text content of
- `fn selection_geometry(self: &Self) -> Vec<(BoundingBox, usize)>` - Get rectangles, and their corresponding line indices, representing the selected portions of
- `fn selection_geometry_with<impl FnMut(BoundingBox, usize)>(self: &Self, f: impl Trait)` - Invoke a callback with each rectangle representing the selected portions of text, and the
- `fn cursor_geometry(self: &Self, size: f32) -> Option<BoundingBox>` - Get a rectangle representing the current caret cursor position.
- `fn ime_cursor_area(self: &Self) -> BoundingBox` - Get a rectangle bounding the text the user is currently editing.
- `fn text(self: &Self) -> SplitString` - Borrow the text content of the buffer.
- `fn raw_text(self: &Self) -> &str` - Borrow the text content of the buffer, including the IME preedit
- `fn generation(self: &Self) -> Generation` - Get the current `Generation` of the layout, to decide whether to draw.
- `fn set_text(self: & mut Self, is: &str)` - Replace the whole text buffer.
- `fn set_width(self: & mut Self, width: Option<f32>)` - Set the width of the layout.
- `fn set_alignment(self: & mut Self, alignment: Alignment)` - Set the alignment of the layout.
- `fn set_scale(self: & mut Self, scale: f32)` - Set the scale for the layout.
- `fn get_scale(self: &Self) -> f32` - Get the current scale for the layout.
- `fn get_font_size(self: &Self) -> f32`
- `fn set_quantize(self: & mut Self, quantize: bool)` - Set whether to quantize the layout coordinates.
- `fn edit_styles(self: & mut Self) -> & mut StyleSet<T>` - Modify the styles provided for this editor.
- `fn get_styles(self: &Self) -> &StyleSet<T>` - Get the current default styles for this editor.
- `fn is_composing(self: &Self) -> bool` - Whether the editor is currently in IME composing mode.
- `fn layout(self: & mut Self, font_cx: & mut FontContext, layout_cx: & mut LayoutContext<T>) -> &Layout<T>` - Get the full read-only details from the layout, which will be updated if necessary.
- `fn try_layout(self: &Self) -> Option<&Layout<T>>` - Get the full read-only details from the layout, if valid.
- `fn refresh_layout(self: & mut Self, font_cx: & mut FontContext, layout_cx: & mut LayoutContext<T>)` - Update the layout if it is dirty.
- `fn new(font_size: f32) -> Self` - Create a new editor, with default font size `font_size`.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## parley::editing::editor::PlainEditorDriver

*Struct*

A short-lived wrapper around [`PlainEditor`].

This can perform operations which require the editor's layout to
be up-to-date by refreshing it as necessary.

**Generic Parameters:**
- 'a
- T

**Fields:**
- `editor: &'a  mut PlainEditor<T>`
- `font_cx: &'a  mut crate::FontContext`
- `layout_cx: &'a  mut crate::LayoutContext<T>`

**Methods:**

- `fn insert_or_replace_selection(self: & mut Self, s: &str)` - Insert at cursor, or replace selection.
- `fn delete_selection(self: & mut Self)` - Delete the selection.
- `fn delete_bytes_before_selection(self: & mut Self, len: NonZeroUsize)` - Delete the specified numbers of bytes before the selection.
- `fn delete_bytes_after_selection(self: & mut Self, len: NonZeroUsize)` - Delete the specified numbers of bytes after the selection.
- `fn delete(self: & mut Self)` - Delete the selection or the next cluster (typical ‘delete’ behavior).
- `fn delete_word(self: & mut Self)` - Delete the selection or up to the next word boundary (typical ‘ctrl + delete’ behavior).
- `fn backdelete(self: & mut Self)` - Delete the selection or the previous cluster (typical ‘backspace’ behavior).
- `fn backdelete_word(self: & mut Self)` - Delete the selection or back to the previous word boundary (typical ‘ctrl + backspace’ behavior).
- `fn set_compose(self: & mut Self, text: &str, cursor: Option<(usize, usize)>)` - Set the IME preedit composing text.
- `fn set_compose_byte_range(self: & mut Self, start: usize, end: usize)` - Set the preedit range to a range of byte indices.
- `fn clear_compose(self: & mut Self)` - Stop IME composing.
- `fn finish_compose(self: & mut Self)` - Commit the IME preedit text, if any.
- `fn move_to_point(self: & mut Self, x: f32, y: f32)` - Move the cursor to the cluster boundary nearest this point in the layout.
- `fn move_to_byte(self: & mut Self, index: usize)` - Move the cursor to a byte index.
- `fn move_to_text_start(self: & mut Self)` - Move the cursor to the start of the buffer.
- `fn move_to_hard_line_start(self: & mut Self)` - Move the cursor to just after the previous hard line break (such as `\n`).
- `fn move_to_line_start(self: & mut Self)` - Move the cursor to the start of the physical line.
- `fn move_to_text_end(self: & mut Self)` - Move the cursor to the end of the buffer.
- `fn move_to_hard_line_end(self: & mut Self)` - Move the cursor to just before the next hard line break (such as `\n`).
- `fn move_to_line_end(self: & mut Self)` - Move the cursor to the end of the physical line.
- `fn move_up(self: & mut Self)` - Move up to the closest physical cluster boundary on the previous line, preserving the horizontal position for repeated movements.
- `fn move_down(self: & mut Self)` - Move down to the closest physical cluster boundary on the next line, preserving the horizontal position for repeated movements.
- `fn move_left(self: & mut Self)` - Move to the next cluster left in visual order.
- `fn move_right(self: & mut Self)` - Move to the next cluster right in visual order.
- `fn move_word_left(self: & mut Self)` - Move to the next word boundary left.
- `fn move_word_right(self: & mut Self)` - Move to the next word boundary right.
- `fn select_all(self: & mut Self)` - Select the whole buffer.
- `fn collapse_selection(self: & mut Self)` - Collapse selection into caret.
- `fn select_to_text_start(self: & mut Self)` - Move the selection focus point to the start of the buffer.
- `fn select_to_hard_line_start(self: & mut Self)` - Move the selection focus point to just after the previous hard line break (such as `\n`).
- `fn select_to_line_start(self: & mut Self)` - Move the selection focus point to the start of the physical line.
- `fn select_to_text_end(self: & mut Self)` - Move the selection focus point to the end of the buffer.
- `fn select_to_hard_line_end(self: & mut Self)` - Move the selection focus point to just before the next hard line break (such as `\n`).
- `fn select_to_line_end(self: & mut Self)` - Move the selection focus point to the end of the physical line.
- `fn select_up(self: & mut Self)` - Move the selection focus point up to the nearest cluster boundary on the previous line, preserving the horizontal position for repeated movements.
- `fn select_down(self: & mut Self)` - Move the selection focus point down to the nearest cluster boundary on the next line, preserving the horizontal position for repeated movements.
- `fn select_left(self: & mut Self)` - Move the selection focus point to the next cluster left in visual order.
- `fn select_right(self: & mut Self)` - Move the selection focus point to the next cluster right in visual order.
- `fn select_word_left(self: & mut Self)` - Move the selection focus point to the next word boundary left.
- `fn select_word_right(self: & mut Self)` - Move the selection focus point to the next word boundary right.
- `fn select_word_at_point(self: & mut Self, x: f32, y: f32)` - Select the word at the point.
- `fn select_line_at_point(self: & mut Self, x: f32, y: f32)` - Select the physical line at the point.
- `fn select_hard_line_at_point(self: & mut Self, x: f32, y: f32)` - Select the "logical" line at the point.
- `fn extend_selection_to_point(self: & mut Self, x: f32, y: f32)` - Move the selection focus point to the cluster boundary closest to point.
- `fn shift_click_extension(self: & mut Self, x: f32, y: f32)` - Move the selection focus point to the cluster boundary closest to point.
- `fn extend_selection_to_byte(self: & mut Self, index: usize)` - Move the selection focus point to a byte index.
- `fn select_byte_range(self: & mut Self, start: usize, end: usize)` - Select a range of byte indices.
- `fn layout(self: & mut Self) -> &Layout<T>` - Get the up-to-date layout for this driver.
- `fn refresh_layout(self: & mut Self)` - Update the layout if needed.



## parley::editing::editor::SplitString

*Struct*

A string which is potentially discontiguous in memory.

This is returned by [`PlainEditor::text`], as the IME preedit
area needs to be efficiently excluded from its return value.

**Generic Parameters:**
- 'source

**Tuple Struct**: `()`

**Methods:**

- `fn chars(self: Self) -> impl Trait` - Get the characters of this string.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &&str) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



