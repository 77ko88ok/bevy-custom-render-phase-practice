**parley > layout > line_break**

# Module: layout::line_break

## Contents

**Structs**

- [`BoxBreakData`](#boxbreakdata) - Information about a "box break" (where control flow has been yielded due to an inline box
- [`BreakLines`](#breaklines) - Line breaking support for a paragraph.
- [`BreakerState`](#breakerstate) - The mutable state of the line breaker.
- [`LineBreakData`](#linebreakdata) - Information about a line break
- [`MaxHeightBreakData`](#maxheightbreakdata) - Information about a "max height break" (where control flow has been yielded due to the

**Enums**

- [`YieldData`](#yielddata) - Reason that the line breaker has yielded control flow

---

## parley::layout::line_break::BoxBreakData

*Struct*

Information about a "box break" (where control flow has been yielded due to an inline box
with kind [`InlineBoxKind::CustomOutOfFlow`] being encountered during layout.

**Fields:**
- `inline_box_id: u64` - The user-supplied ID for the inline box
- `inline_box_index: usize` - The index of the inline box within `Layout::inline_boxes()`
- `advance: f32` - The current advance of the line (up to but *not* including the `CustomOutOfFlow` box)

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## parley::layout::line_break::BreakLines

*Struct*

Line breaking support for a paragraph.

**Generic Parameters:**
- 'a
- B

**Methods:**

- `fn state(self: &Self) -> &BreakerState`
- `fn state_mut(self: & mut Self) -> & mut BreakerState`
- `fn revert_to(self: & mut Self, state: BreakerState)` - Reverts the to an externally saved state.
- `fn revert(self: & mut Self) -> bool` - Reverts the last computed line, returning to the previous state.
- `fn committed_y(self: &Self) -> f64` - Returns the y-coordinate of the top of the current line
- `fn is_done(self: &Self) -> bool` - Returns true if all the text has been placed into lines.
- `fn break_next(self: & mut Self) -> Option<YieldData>` - Computes the next line in the paragraph. Returns the advance and size
- `fn break_next_with_length(self: & mut Self, max_chars: u32) -> Option<()>` - Computes the next line in the paragraph by character count.
- `fn break_remaining(self: Self, max_advance: f32)` - Breaks all remaining lines with the specified maximum advance. This
- `fn finish(self: Self)` - Consumes the line breaker and finalizes all line computations.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



## parley::layout::line_break::BreakerState

*Struct*

The mutable state of the line breaker.

This is exposed so that callers using [`BreakLines`] directly can inspect and
adjust line geometry between calls to [`BreakLines::break_next`].

A `BreakerState` can be cloned and later passed to [`BreakLines::revert_to`]
to retry layout from a saved checkpoint.

**Methods:**

- `fn append_cluster_to_line(self: & mut Self, next_x: f32, clusters_height: f32)` - Add the cluster(s) currently being evaluated to the current line
- `fn append_inline_box_to_line(self: & mut Self, next_x: f32, box_height: f32)` - Add inline box to line
- `fn layout_max_advance(self: &Self) -> f32` - Get the max-advance of the entire layout
- `fn set_layout_max_advance(self: & mut Self, advance: f32)` - Set the max-advance of the entire layout
- `fn line_max_advance(self: &Self) -> f32` - Get the max-advance of the current line
- `fn set_line_max_advance(self: & mut Self, advance: f32)` - Set the max-advance of the current line
- `fn line_max_height(self: &Self) -> f32` - Get the max-height of the current line
- `fn set_line_max_height(self: & mut Self, height: f32)` - Set the max-height of the current line.
- `fn line_x(self: &Self) -> f32` - Get the x-offset of the current line
- `fn set_line_x(self: & mut Self, x: f32)` - Set the x-offset for the current line.
- `fn line_y(self: &Self) -> f64` - Get the y-offset of the current line
- `fn set_line_y(self: & mut Self, y: f64)` - Set the y-offset for the current line.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## parley::layout::line_break::LineBreakData

*Struct*

Information about a line break

**Fields:**
- `reason: crate::layout::BreakReason` - The reason for the line break (see [`BreakReason`] for details)
- `advance: f32` - The computed advance (width) of the line
- `line_height: f32` - The computed height of the line
- `line_y_start: f64` - The position of the top of the line
- `line_y_end: f64` - The position of the bottom of the line

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## parley::layout::line_break::MaxHeightBreakData

*Struct*

Information about a "max height break" (where control flow has been yielded due to the
line's configured max height being exceeded by content by laid out into the line).

**Fields:**
- `advance: f32` - The current advance of the in-progress line
- `line_height: f32` - The current line height of the in-progress line

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## parley::layout::line_break::YieldData

*Enum*

Reason that the line breaker has yielded control flow

**Variants:**
- `LineBreak(LineBreakData)` - Control flow was yielded because a line break occurred.
- `MaxHeightExceeded(MaxHeightBreakData)` - Control flow was yielded because content on the line caused the line to exceed the max height
- `InlineBoxBreak(BoxBreakData)` - Control flow was yielded because an inline box with kind [`InlineBoxKind::CustomOutOfFlow`]

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



