**skrifa > color**

# Module: color

## Contents

**Structs**

- [`ColorGlyph`](#colorglyph) - A representation of a color glyph that can be painted through a sequence of [`ColorPainter`] callbacks.
- [`ColorGlyphCollection`](#colorglyphcollection) - Collection of color glyphs.
- [`ColorPalette`](#colorpalette) - A single color palette.
- [`ColorPalettes`](#colorpalettes) - Collection of color palettes for color glyphs.
- [`ColorStop`](#colorstop) - A color stop of a gradient.

**Enums**

- [`Brush`](#brush) - A fill type of a COLRv1 glyph (solid fill or various gradient types).
- [`ColorGlyphFormat`](#colorglyphformat) - Distinguishes available color glyph formats.
- [`PaintCachedColorGlyph`](#paintcachedcolorglyph) - Signals success of request to draw a COLRv1 sub glyph from cache.
- [`PaintError`](#painterror) - An error during drawing a COLR glyph.

**Traits**

- [`ColorPainter`](#colorpainter) - A group of required painting callbacks to be provided by the client.

---

## skrifa::color::Brush

*Enum*

A fill type of a COLRv1 glyph (solid fill or various gradient types).

The client receives the information about the fill type in the
[`fill`](ColorPainter::fill) callback of the [`ColorPainter`] trait.

**Generic Parameters:**
- 'a

**Variants:**
- `Solid{ palette_index: u16, alpha: f32 }` - A solid fill with the color specified by `palette_index`. The respective
- `LinearGradient{ p0: read_fonts::Point<f32>, p1: read_fonts::Point<f32>, color_stops: &'a [ColorStop], extend: Extend }` - A linear gradient, normalized from the P0, P1 and P2 representation in
- `RadialGradient{ c0: read_fonts::Point<f32>, r0: f32, c1: read_fonts::Point<f32>, r1: f32, color_stops: &'a [ColorStop], extend: Extend }` - A radial gradient, with color stops normalized to the range of 0 to 1.
- `SweepGradient{ c0: read_fonts::Point<f32>, start_angle: f32, end_angle: f32, color_stops: &'a [ColorStop], extend: Extend }` - A sweep gradient, also called conical gradient. The color stops are

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## skrifa::color::ColorGlyph

*Struct*

A representation of a color glyph that can be painted through a sequence of [`ColorPainter`] callbacks.

**Generic Parameters:**
- 'a

**Methods:**

- `fn format(self: &Self) -> ColorGlyphFormat` - Returns the version of the color table from which this outline was
- `fn bounding_box<impl Into<LocationRef<'a>>>(self: &Self, location: impl Trait, size: Size) -> Option<BoundingBox<f32>>` - Returns the bounding box.
- `fn paint<impl Into<LocationRef<'a>>, impl ColorPainter>(self: &Self, location: impl Trait, painter: & mut impl Trait) -> Result<(), PaintError>` - Evaluates the paint graph at the specified location in variation space

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## skrifa::color::ColorGlyphCollection

*Struct*

Collection of color glyphs.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(font: &FontRef<'a>) -> Self` - Creates a new collection of paintable color glyphs for the given font.
- `fn get_with_format(self: &Self, glyph_id: GlyphId, glyph_format: ColorGlyphFormat) -> Option<ColorGlyph<'a>>` - Returns the color glyph representation for the given glyph identifier,
- `fn get(self: &Self, glyph_id: GlyphId) -> Option<ColorGlyph<'a>>` - Returns a color glyph representation for the given glyph identifier if

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## skrifa::color::ColorGlyphFormat

*Enum*

Distinguishes available color glyph formats.

**Variants:**
- `ColrV0`
- `ColrV1`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## skrifa::color::ColorPainter

*Trait*

A group of required painting callbacks to be provided by the client.

Each callback is executing a particular drawing or canvas transformation
operation. The trait's callback functions are invoked when
[`paint`](ColorGlyph::paint) is called with a [`ColorPainter`] trait
object. The documentation for each function describes what actions are to be
executed using the client side 2D graphics API, usually by performing some
kind of canvas operation.

**Methods:**

- `push_transform`: Push the specified transform by concatenating it to the current
- `pop_transform`: Restore the transformation matrix to the state before the previous
- `push_clip_glyph`: Apply a clip path in the shape of glyph specified by `glyph_id`.
- `push_clip_box`: Apply a clip rectangle specified by `clip_rect`.
- `pop_clip`: Restore the clip state to the state before a previous
- `fill`: Fill the current clip area with the specified gradient fill.
- `fill_glyph`: Combined clip and fill operation.
- `paint_cached_color_glyph`: Optionally implement this method: Draw an unscaled COLRv1 glyph given
- `push_layer`: Open a new layer, and merge the layer down using `composite_mode` when
- `pop_layer`: Merge the pushed layer down using `composite_mode` passed to the matching
- `pop_layer_with_mode`: Alternative version of [`push_layer`](ColorPainter::push_layer) where the



## skrifa::color::ColorPalette

*Struct*

A single color palette.

**Generic Parameters:**
- 'a

**Methods:**

- `fn colors(self: &Self) -> &[Color]` - Returns the colors contained within this palette.
- `fn palette_type(self: &Self) -> Option<cpal::PaletteType>` - Returns this palette's type flags (currently, whether this palette is appropriate for use on
- `fn label(self: &Self) -> Option<StringId>` - Returns this palette's label/name, if present.
- `fn index(self: &Self) -> u16` - Returns this palette's index in the CPAL table.



## skrifa::color::ColorPalettes

*Struct*

Collection of color palettes for color glyphs.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(font: &FontRef<'a>) -> Self` - Creates a new collection of color palettes for the given font.
- `fn len(self: &Self) -> u16` - Returns the total number of palettes in this collection (0 if this collection's font has no
- `fn is_empty(self: &Self) -> bool` - Returns true if the collection is empty.
- `fn get(self: &Self, index: u16) -> Option<ColorPalette>` - Returns the color palette at the given index. The palette at index 0 is the default palette.
- `fn color_label(self: &Self, color_index: u16) -> Option<StringId>` - Returns the label/name for a given color, if present (labels are per-color, but shared



## skrifa::color::ColorStop

*Struct*

A color stop of a gradient.

All gradient callbacks of [`ColorPainter`] normalize color stops to be in the range of 0
to 1.

**Fields:**
- `offset: f32`
- `palette_index: u16` - Specifies a color from the `CPAL` table.
- `alpha: f32` - Additional alpha value, to be multiplied with the color above before use.

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## skrifa::color::PaintCachedColorGlyph

*Enum*

Signals success of request to draw a COLRv1 sub glyph from cache.

Result of [`paint_cached_color_glyph`](ColorPainter::paint_cached_color_glyph)
through which the client signals whether a COLRv1 glyph referenced by
another COLRv1 glyph was drawn from cache or whether the glyph's subgraph
should be traversed by the skria side COLRv1 implementation.

**Variants:**
- `Ok` - The specified COLRv1 glyph has been successfully painted client side.
- `Unimplemented` - The client does not implement drawing COLRv1 glyphs from cache and the



## skrifa::color::PaintError

*Enum*

An error during drawing a COLR glyph.

This covers inconsistencies in the COLRv1 paint graph as well as downstream
parse errors from read-fonts.

**Variants:**
- `ParseError(read_fonts::ReadError)`
- `GlyphNotFound(read_fonts::GlyphId)`
- `PaintCycleDetected`
- `DepthLimitExceeded`

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> Option<&dyn core::error::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: ReadError) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



