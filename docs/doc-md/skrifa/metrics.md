**skrifa > metrics**

# Module: metrics

## Contents

**Structs**

- [`Decoration`](#decoration) - Metrics for a text decoration.
- [`GlyphMetrics`](#glyphmetrics) - Glyph specific metrics.
- [`Metrics`](#metrics) - Metrics that apply to all glyphs in a font.

**Type Aliases**

- [`BoundingBox`](#boundingbox) - Type for a bounding box with single precision floating point coordinates.

---

## skrifa::metrics::BoundingBox

*Type Alias*: `read_fonts::types::BoundingBox<f32>`

Type for a bounding box with single precision floating point coordinates.



## skrifa::metrics::Decoration

*Struct*

Metrics for a text decoration.

This represents the suggested offset and thickness of an underline
or strikeout text decoration.

**Fields:**
- `offset: f32` - Offset to the top of the decoration from the baseline.
- `thickness: f32` - Thickness of the decoration.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## skrifa::metrics::GlyphMetrics

*Struct*

Glyph specific metrics.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new<impl Into<LocationRef<'a>>>(font: &FontRef<'a>, size: Size, location: impl Trait) -> Self` - Creates new glyph metrics from the given font, size, and location in
- `fn glyph_count(self: &Self) -> u32` - Returns the number of available glyphs in the font.
- `fn advance_width(self: &Self, glyph_id: GlyphId) -> Option<f32>` - Returns the advance width for the specified glyph.
- `fn left_side_bearing(self: &Self, glyph_id: GlyphId) -> Option<f32>` - Returns the left side bearing for the specified glyph.
- `fn bounds(self: &Self, glyph_id: GlyphId) -> Option<BoundingBox>` - Returns the bounding box for the specified glyph.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## skrifa::metrics::Metrics

*Struct*

Metrics that apply to all glyphs in a font.

These are retrieved for a specific position in the design space.

This metrics here are derived from the following tables:
* [head](https://learn.microsoft.com/en-us/typography/opentype/spec/head): `units_per_em`, `bounds`
* [maxp](https://learn.microsoft.com/en-us/typography/opentype/spec/maxp): `glyph_count`
* [post](https://learn.microsoft.com/en-us/typography/opentype/spec/post): `is_monospace`, `italic_angle`, `underline`
* [OS/2](https://learn.microsoft.com/en-us/typography/opentype/spec/os2): `average_width`, `cap_height`,
  `x_height`, `strikeout`, as well as the line metrics: `ascent`, `descent`, `leading` if the `USE_TYPOGRAPHIC_METRICS`
  flag is set or the `hhea` line metrics are zero (the Windows metrics are used as a last resort).
* [hhea](https://learn.microsoft.com/en-us/typography/opentype/spec/hhea): `max_width`, as well as the line metrics:
  `ascent`, `descent`, `leading` if they are non-zero and the `USE_TYPOGRAPHIC_METRICS` flag is not set in the OS/2 table

For variable fonts, deltas are computed using the  [MVAR](https://learn.microsoft.com/en-us/typography/opentype/spec/MVAR)
table.

**Fields:**
- `units_per_em: u16` - Number of font design units per em unit.
- `glyph_count: u16` - Number of glyphs in the font.
- `is_monospace: bool` - True if the font is not proportionally spaced.
- `italic_angle: f32` - Italic angle in counter-clockwise degrees from the vertical. Zero for upright text,
- `ascent: f32` - Distance from the baseline to the top of the alignment box.
- `descent: f32` - Distance from the baseline to the bottom of the alignment box.
- `leading: f32` - Recommended additional spacing between lines.
- `cap_height: Option<f32>` - Distance from the baseline to the top of a typical English capital.
- `x_height: Option<f32>` - Distance from the baseline to the top of the lowercase "x" or
- `average_width: Option<f32>` - Average width of all non-zero width characters in the font.
- `max_width: Option<f32>` - Maximum advance width of all characters in the font.
- `underline: Option<Decoration>` - Metrics for an underline decoration.
- `strikeout: Option<Decoration>` - Metrics for a strikeout decoration.
- `bounds: Option<BoundingBox>` - Union of minimum and maximum extents for all glyphs in the font.

**Methods:**

- `fn new<'a, impl Into<LocationRef<'a>>>(font: &FontRef<'a>, size: Size, location: impl Trait) -> Self` - Creates new metrics for the given font, size, and location in

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



