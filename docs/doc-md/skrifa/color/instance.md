**skrifa > color > instance**

# Module: color::instance

## Contents

**Structs**

- [`ColorStops`](#colorstops) - Collection of [`ColorStop`] or [`VarColorStop`].
- [`ColrInstance`](#colrinstance) - Combination of a `COLR` table and a location in variation space for
- [`ResolvedColorStop`](#resolvedcolorstop) - Simplified version of a [`ColorStop`] or [`VarColorStop`] with applied

**Enums**

- [`ResolvedPaint`](#resolvedpaint) - Simplified version of `Paint` with applied variation deltas.

---

## skrifa::color::instance::ColorStops

*Struct*

Collection of [`ColorStop`] or [`VarColorStop`].

**Generic Parameters:**
- 'a



## skrifa::color::instance::ColrInstance

*Struct*

Combination of a `COLR` table and a location in variation space for
resolving paints.

See [`resolve_paint`], [`ColorStops::resolve`] and [`resolve_clip_box`].

**Generic Parameters:**
- 'a



## skrifa::color::instance::ResolvedColorStop

*Struct*

Simplified version of a [`ColorStop`] or [`VarColorStop`] with applied
variation deltas.

**Fields:**
- `offset: f32`
- `palette_index: u16`
- `alpha: f32`



## skrifa::color::instance::ResolvedPaint

*Enum*

Simplified version of `Paint` with applied variation deltas.

These are constructed with the [`resolve_paint`] function.

This is roughly equivalent to FreeType's
[`FT_COLR_Paint`](https://freetype.org/freetype2/docs/reference/ft2-layer_management.html#ft_colr_paint)
type.

**Generic Parameters:**
- 'a

**Variants:**
- `ColrLayers{ range: core::ops::Range<usize> }`
- `Solid{ palette_index: u16, alpha: f32 }`
- `LinearGradient{ x0: f32, y0: f32, x1: f32, y1: f32, x2: f32, y2: f32, color_stops: ColorStops<'a>, extend: Extend }`
- `RadialGradient{ x0: f32, y0: f32, radius0: f32, x1: f32, y1: f32, radius1: f32, color_stops: ColorStops<'a>, extend: Extend }`
- `SweepGradient{ center_x: f32, center_y: f32, start_angle: f32, end_angle: f32, color_stops: ColorStops<'a>, extend: Extend }`
- `Glyph{ glyph_id: read_fonts::GlyphId16, paint: Paint<'a> }`
- `ColrGlyph{ glyph_id: read_fonts::GlyphId16 }`
- `Transform{ xx: f32, yx: f32, xy: f32, yy: f32, dx: f32, dy: f32, paint: Paint<'a> }`
- `Translate{ dx: f32, dy: f32, paint: Paint<'a> }`
- `Scale{ scale_x: f32, scale_y: f32, around_center: Option<read_fonts::Point<f32>>, paint: Paint<'a> }`
- `Rotate{ angle: f32, around_center: Option<read_fonts::Point<f32>>, paint: Paint<'a> }`
- `Skew{ x_skew_angle: f32, y_skew_angle: f32, around_center: Option<read_fonts::Point<f32>>, paint: Paint<'a> }`
- `Composite{ source_paint: Paint<'a>, mode: CompositeMode, backdrop_paint: Paint<'a> }`



