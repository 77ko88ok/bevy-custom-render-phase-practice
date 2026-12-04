**bevy_gizmos > stroke_text**

# Module: stroke_text

## Contents

**Structs**

- [`StrokeFont`](#strokefont) - A stroke font containing glyphs for the 95 printable ASCII codes.
- [`StrokeTextLayout`](#stroketextlayout) - Stroke text layout

---

## bevy_gizmos::stroke_text::StrokeFont

*Struct*

A stroke font containing glyphs for the 95 printable ASCII codes.

**Generic Parameters:**
- 'a

**Fields:**
- `line_height: f32` - Baseline-to-baseline line height ratio.
- `height: f32` - Full glyph height (cap + descender) in font units.
- `cap_height: f32` - Cap height in font units.
- `advance: i8` - Advance used for unsupported glyphs.
- `positions: &'a [[i8; 2]]` - Raw glyph point positions.
- `strokes: &'a [core::ops::Range<usize>]` - Stroke ranges into `positions`.
- `glyphs: &'a [(i8, core::ops::Range<usize>); 95]` - Glyph advances and stroke ranges.

**Methods:**

- `fn layout(self: &'a Self, sections: &'a [(&'a str, Color)], font_size: f32) -> StrokeTextLayout<'a>` - Builds a `StrokeTextLayout` for `sections` at the requested `font_size`.
- `fn get_glyph(self: &Self, c: char) -> Option<(i8, Range<usize>)>` - Get the advance and stroke point ranges for a glyph.
- `fn get_glyph_advance(self: &Self, c: char) -> Option<i8>` - Get the advance for a glyph.



## bevy_gizmos::stroke_text::StrokeTextLayout

*Struct*

Stroke text layout

**Generic Parameters:**
- 'a

**Methods:**

- `fn measure(self: &Self) -> Vec2` - Computes the width and height of the text layout.
- `fn render(self: &'a Self) -> impl Trait` - Returns an iterator over the font strokes for this text layout, grouped into polylines



