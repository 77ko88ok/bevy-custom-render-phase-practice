**parley > layout > layout**

# Module: layout::layout

## Contents

**Structs**

- [`Layout`](#layout) - Text layout.

---

## parley::layout::layout::Layout

*Struct*

Text layout.

The [`Debug`] implementation prints a compact summary by default.
The alternate form (`{:#?}`) formats the full underlying data.

[`Debug`]: core::fmt::Debug

**Generic Parameters:**
- B

**Methods:**

- `fn new() -> Self` - Creates an empty layout.
- `fn scale(self: &Self) -> f32` - Returns the scale factor provided when creating the layout.
- `fn styles(self: &Self) -> &[Style<B>]` - Returns the style collection for the layout.
- `fn layout_max_advance(self: &Self) -> f32` - The `max_advance` that was used to line break the `Layout`
- `fn width(self: &Self) -> f32` - Returns the computed width of the layout excluding the width of trailing whitespace.
- `fn full_width(self: &Self) -> f32` - Returns the computed width of the layout including the width of trailing whitespace.
- `fn calculate_content_widths(self: &Self) -> ContentWidths` - Calculates the lower and upper bounds on the width of the layout. These
- `fn height(self: &Self) -> f32` - Returns the height of the layout.
- `fn len(self: &Self) -> usize` - Returns the number of lines in the layout.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the layout is empty.
- `fn get(self: &Self, index: usize) -> Option<Line<B>>` - Returns the line at the specified index.
- `fn is_rtl(self: &Self) -> bool` - Returns `true` if the dominant direction of the layout is right-to-left.
- `fn inline_boxes(self: &Self) -> &[InlineBox]`
- `fn inline_boxes_mut(self: & mut Self) -> & mut [InlineBox]`
- `fn lines(self: &Self) -> impl Trait` - Returns an iterator over the lines in the layout.
- `fn set_text_indent(self: & mut Self, amount: f32, options: IndentOptions)` - Sets the text-indent for the layout.
- `fn break_lines(self: & mut Self) -> BreakLines<B>` - Returns line breaker to compute lines for the layout.
- `fn break_all_lines(self: & mut Self, max_advance: Option<f32>)` - Breaks all lines with the specified maximum advance.
- `fn align(self: & mut Self, alignment: Alignment, options: AlignmentOptions)` - Apply alignment to the layout.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



