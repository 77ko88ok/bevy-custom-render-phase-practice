**swash > metrics**

# Module: metrics

## Contents

**Structs**

- [`GlyphMetrics`](#glyphmetrics) - Glyph advances, side bearings and vertical origins.
- [`Metrics`](#metrics) - Global font metrics.
- [`MetricsProxy`](#metricsproxy) - Proxy for rematerializing metrics.

---

## swash::metrics::GlyphMetrics

*Struct*

Glyph advances, side bearings and vertical origins.

**Generic Parameters:**
- 'a

**Methods:**

- `fn units_per_em(self: &Self) -> u16` - Returns the number of font design units per em unit.
- `fn glyph_count(self: &Self) -> u16` - Returns the number of glyphs in the font.
- `fn has_vertical_metrics(self: &Self) -> bool` - Returns true if the font provides canonical vertical glyph metrics.
- `fn has_variations(self: &Self) -> bool` - Returns true if variations are supported.
- `fn scale(self: &Self, ppem: f32) -> Self` - Creates a new set of metrics scaled for the specified pixels
- `fn linear_scale(self: &Self, scale: f32) -> Self` - Creates a new set of metrics scaled by the specified factor.
- `fn advance_width(self: &Self, glyph_id: GlyphId) -> f32` - Returns the horizontal advance for the specified glyph.
- `fn lsb(self: &Self, glyph_id: GlyphId) -> f32` - Returns the left side bearing for the specified glyph.
- `fn advance_height(self: &Self, glyph_id: GlyphId) -> f32` - Returns the vertical advance for the specified glyph.
- `fn tsb(self: &Self, glyph_id: GlyphId) -> f32` - Returns the top side bearing for the specified glyph.
- `fn vertical_origin(self: &Self, glyph_id: GlyphId) -> f32` - Returns the vertical origin for the specified glyph id.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## swash::metrics::Metrics

*Struct*

Global font metrics.

**Fields:**
- `units_per_em: u16` - Number of font design units per em unit.
- `glyph_count: u16` - Number of glyphs in the font.
- `is_monospace: bool` - True if the font is monospace.
- `has_vertical_metrics: bool` - True if the font provides canonical vertical metrics.
- `ascent: f32` - Distance from the baseline to the top of the alignment box.
- `descent: f32` - Distance from the baseline to the bottom of the alignment box.
- `leading: f32` - Recommended additional spacing between lines.
- `vertical_ascent: f32` - Distance from the vertical center baseline to the right edge of
- `vertical_descent: f32` - Distance from the vertical center baseline to the left edge of
- `vertical_leading: f32` - Recommended additional spacing between columns.
- `cap_height: f32` - Distance from the baseline to the top of a typical English capital.
- `x_height: f32` - Distance from the baseline to the top of the lowercase "x" or
- `average_width: f32` - Average width of all non-zero characters in the font.
- `max_width: f32` - Maximum advance width of all characters in the font.
- `underline_offset: f32` - Recommended distance from the baseline to the top of an underline
- `strikeout_offset: f32` - Recommended distance from the baseline to the top of a strikeout
- `stroke_size: f32` - Recommended thickness of an underline or strikeout stroke.

**Methods:**

- `fn scale(self: &Self, ppem: f32) -> Self` - Creates a new set of metrics scaled for the specified pixels
- `fn linear_scale(self: &Self, s: f32) -> Self` - Creates a new set of metrics scaled by the specified factor.

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## swash::metrics::MetricsProxy

*Struct*

Proxy for rematerializing metrics.

**Methods:**

- `fn from_font(font: &FontRef) -> Self` - Creates a metrics proxy for the specified font.
- `fn materialize_metrics(self: &Self, font: &FontRef, coords: &[NormalizedCoord]) -> Metrics` - Materializes font metrics for the specified font and
- `fn materialize_glyph_metrics<'a>(self: &Self, font: &FontRef<'a>, coords: &'a [NormalizedCoord]) -> GlyphMetrics<'a>` - Materializes glyph metrics for the specified font and
- `fn units_per_em(self: &Self) -> u16` - Returns the number of font design units per em unit.
- `fn glyph_count(self: &Self) -> u16` - Returns the number of glyphs in the font.

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



