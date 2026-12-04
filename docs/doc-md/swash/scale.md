**swash > scale**

# Module: scale

## Contents

**Modules**

- [`image`](#image) - Rendered glyph image.
- [`outline`](#outline) - Glyph outline.

**Structs**

- [`Render`](#render) - Builder type for rendering a glyph into an image.
- [`ScaleContext`](#scalecontext) - Context that manages caches and scratch buffers for scaling.
- [`Scaler`](#scaler) - Scales outline and bitmap glyphs.
- [`ScalerBuilder`](#scalerbuilder) - Builder for configuring a scaler.

**Enums**

- [`Source`](#source) - Glyph sources for the renderer.
- [`StrikeWith`](#strikewith) - Bitmap strike selection mode.

**Type Aliases**

- [`PaletteIndex`](#paletteindex) - Index of a color palette.
- [`StrikeIndex`](#strikeindex) - Index of a bitmap strike.

---

## swash::scale::PaletteIndex

*Type Alias*: `u16`

Index of a color palette.



## swash::scale::Render

*Struct*

Builder type for rendering a glyph into an image.

See the module level [documentation](index.html#rendering) for detail.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(sources: &'a [Source]) -> Self` - Creates a new builder for configuring rendering using the specified
- `fn format(self: & mut Self, format: Format) -> & mut Self` - Specifies the target format for rasterizing an outline. Default is
- `fn style<impl Into<Style<'a>>>(self: & mut Self, style: impl Trait) -> & mut Self` - Specifies the path style to use when rasterizing an outline. Default is
- `fn offset(self: & mut Self, offset: Vector) -> & mut Self` - Specifies an additional offset to apply when rasterizing an outline.
- `fn transform(self: & mut Self, transform: Option<Transform>) -> & mut Self` - Specifies a transformation matrix to apply when rasterizing an
- `fn embolden(self: & mut Self, strength: f32) -> & mut Self` - Specifies the strength of a faux bold transform to apply when
- `fn default_color(self: & mut Self, color: [u8; 4]) -> & mut Self` - Specifies an RGBA color to use when rasterizing layers of a color
- `fn render_into(self: &Self, scaler: & mut Scaler, glyph_id: GlyphId, image: & mut Image) -> bool` - Renders the specified glyph using the current configuration into the
- `fn render(self: &Self, scaler: & mut Scaler, glyph_id: GlyphId) -> Option<Image>` - Renders the specified glyph using the current configuration.



## swash::scale::ScaleContext

*Struct*

Context that manages caches and scratch buffers for scaling.

See the module level [documentation](index.html#building-the-scaler) for detail.

**Methods:**

- `fn new() -> Self` - Creates a new scaling context.
- `fn with_max_entries(max_entries: usize) -> Self` - Creates a new scaling context with the specified maximum number of
- `fn builder<'a, impl Into<FontRef<'a>>>(self: &'a  mut Self, font: impl Trait) -> ScalerBuilder<'a>` - Creates a new builder for constructing a scaler with this context
- `fn builder_with_id<'a, impl Into<FontRef<'a>>>(self: &'a  mut Self, font: impl Trait, id: [u64; 2]) -> ScalerBuilder<'a>` - Creates a new builder for constructing a scaler with this context,

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## swash::scale::Scaler

*Struct*

Scales outline and bitmap glyphs.

See the module level [documentation](index.html#outlines-and-bitmaps) for detail.

**Generic Parameters:**
- 'a

**Methods:**

- `fn has_outlines(self: &Self) -> bool` - Returns true if scalable glyph outlines are available.
- `fn scale_outline_into(self: & mut Self, glyph_id: GlyphId, outline: & mut Outline) -> bool` - Scales an outline for the specified glyph into the provided outline.
- `fn scale_outline(self: & mut Self, glyph_id: GlyphId) -> Option<Outline>` - Scales an outline for the specified glyph.
- `fn has_color_outlines(self: &Self) -> bool` - Returns true if scalable color glyph outlines are available.
- `fn scale_color_outline_into(self: & mut Self, glyph_id: GlyphId, outline: & mut Outline) -> bool` - Scales a color outline for the specified glyph into the provided outline.
- `fn scale_color_outline(self: & mut Self, glyph_id: GlyphId) -> Option<Outline>` - Scales a color outline for the specified glyph.
- `fn has_bitmaps(self: &Self) -> bool` - Returns true if alpha bitmaps are available.
- `fn scale_bitmap_into(self: & mut Self, glyph_id: u16, strike: StrikeWith, image: & mut Image) -> bool` - Scales a bitmap for the specified glyph and mode into the provided image.
- `fn scale_bitmap(self: & mut Self, glyph_id: u16, strike: StrikeWith) -> Option<Image>` - Scales a bitmap for the specified glyph and mode.
- `fn has_color_bitmaps(self: &Self) -> bool` - Returns true if color bitmaps are available.
- `fn scale_color_bitmap_into(self: & mut Self, glyph_id: u16, strike: StrikeWith, image: & mut Image) -> bool` - Scales a color bitmap for the specified glyph and mode into the provided image.
- `fn scale_color_bitmap(self: & mut Self, glyph_id: u16, strike: StrikeWith) -> Option<Image>` - Scales a color bitmap for the specified glyph and mode.



## swash::scale::ScalerBuilder

*Struct*

Builder for configuring a scaler.

**Generic Parameters:**
- 'a

**Methods:**

- `fn size(self: Self, ppem: f32) -> Self` - Specifies the font size in pixels per em. The default value is `0` which will produce
- `fn hint(self: Self, yes: bool) -> Self` - Specifies whether to apply hinting to outlines. The default value is `false`.
- `fn variations<I>(self: Self, settings: I) -> Self` - Adds variation settings to the scaler.
- `fn normalized_coords<I>(self: Self, coords: I) -> Self` - Specifies the variation settings in terms of normalized coordinates. This will replace
- `fn build(self: Self) -> Scaler<'a>` - Builds a scaler for the current configuration.



## swash::scale::Source

*Enum*

Glyph sources for the renderer.

**Variants:**
- `Outline` - Scalable outlines.
- `ColorOutline(PaletteIndex)` - Layered color scalable outlines.
- `Bitmap(StrikeWith)` - Embedded alpha bitmaps.
- `ColorBitmap(StrikeWith)` - Embedded color bitmaps.

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## swash::scale::StrikeIndex

*Type Alias*: `u32`

Index of a bitmap strike.



## swash::scale::StrikeWith

*Enum*

Bitmap strike selection mode.

**Variants:**
- `ExactSize` - Load a bitmap only if the exact size is available.
- `BestFit` - Load a bitmap of the best available size.
- `LargestSize` - Loads a bitmap of the largest size available.
- `Index(StrikeIndex)` - Load a bitmap from the specified strike.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## Module: image

Rendered glyph image.



## Module: outline

Glyph outline.



