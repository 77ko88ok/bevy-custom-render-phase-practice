**parley > layout > line**

# Module: layout::line

## Contents

**Structs**

- [`GlyphRun`](#glyphrun) - Sequence of fully positioned glyphs with the same style.
- [`Line`](#line) - Line in a text layout.
- [`LineMetrics`](#linemetrics) - Metrics information for a line.
- [`PositionedInlineBox`](#positionedinlinebox) - The computed position of an inline box within a layout

**Enums**

- [`PositionedLayoutItem`](#positionedlayoutitem) - The computed result of an item (glyph run or inline box) within a layout

---

## parley::layout::line::GlyphRun

*Struct*

Sequence of fully positioned glyphs with the same style.

**Generic Parameters:**
- 'a
- B

**Methods:**

- `fn run(self: &Self) -> &Run<'a, B>` - Returns the underlying run.
- `fn style(self: &Self) -> &Style<B>` - Returns the associated style.
- `fn baseline(self: &Self) -> f32` - Returns the offset to the baseline.
- `fn offset(self: &Self) -> f32` - Returns the offset to the first glyph along the baseline.
- `fn advance(self: &Self) -> f32` - Returns the total advance of the run.
- `fn glyphs(self: &'a Self) -> impl Trait` - Returns an iterator over the glyphs in the run.
- `fn positioned_glyphs(self: &'a Self) -> impl Trait` - Returns an iterator over the fully positioned glyphs in the run.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## parley::layout::line::Line

*Struct*

Line in a text layout.

**Generic Parameters:**
- 'a
- B

**Methods:**

- `fn metrics(self: &Self) -> &LineMetrics` - Returns the metrics for the line.
- `fn break_reason(self: &Self) -> BreakReason`
- `fn text_range(self: &Self) -> Range<usize>` - Returns the range of text for the line.
- `fn len(self: &Self) -> usize` - Returns the number of items in the line.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the line is empty.
- `fn runs(self: &Self) -> impl Trait` - Returns an iterator over the runs for the line.
- `fn items(self: &Self) -> impl Trait` - Returns an iterator over the glyph runs for the line.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## parley::layout::line::LineMetrics

*Struct*

Metrics information for a line.

**Fields:**
- `ascent: f32` - Typographic ascent.
- `descent: f32` - Typographic descent.
- `leading: f32` - Typographic leading.
- `line_height: f32` - The absolute line height (in layout units).
- `baseline: f32` - Offset to the baseline.
- `offset: f32` - Offset for alignment.
- `advance: f32` - Full advance of the line, including trailing whitespace.
- `trailing_whitespace: f32` - Advance of trailing whitespace.
- `inline_min_coord: f32` - Minimum coordinate in the line direction.
- `inline_max_coord: f32` - Maximum coordinate in the line direction.
- `block_min_coord: f32` - Minimum coordinate in the direction orthogonal to line
- `block_max_coord: f32` - Maximum coordinate in the direction orthogonal to line

**Methods:**

- `fn size(self: &Self) -> f32` - Returns the size of the line

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



## parley::layout::line::PositionedInlineBox

*Struct*

The computed position of an inline box within a layout

**Fields:**
- `x: f32`
- `y: f32`
- `width: f32`
- `height: f32`
- `id: u64`
- `kind: crate::InlineBoxKind`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## parley::layout::line::PositionedLayoutItem

*Enum*

The computed result of an item (glyph run or inline box) within a layout

**Generic Parameters:**
- 'a
- B

**Variants:**
- `GlyphRun(GlyphRun<'a, B>)`
- `InlineBox(PositionedInlineBox)`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



