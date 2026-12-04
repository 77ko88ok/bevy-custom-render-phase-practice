**harfrust > hb > face**

# Module: hb::face

## Contents

**Structs**

- [`BasicFontMetrics`](#basicfontmetrics)
- [`FontRefData`](#fontrefdata)
- [`GlyphExtents`](#glyphextents) - Glyph ink extents in font units.
- [`ShapeOptions`](#shapeoptions) - Options which can be used to configure shaping.
- [`ShaperBuilder`](#shaperbuilder) - Builder type for constructing a [`Shaper`](crate::Shaper).
- [`ShaperData`](#shaperdata) - Data required for shaping with a single font.
- [`ShaperInstance`](#shaperinstance) - An instance of a variable font.
- [`hb_font_t`](#hb_font_t) - A configured shaper.

**Enums**

- [`FontKind`](#fontkind)

---

## harfrust::hb::face::BasicFontMetrics

*Struct*

**Fields:**
- `units_per_em: u16`
- `num_glyphs: u32`
- `ascent: i16`
- `descent: i16`



## harfrust::hb::face::FontKind

*Enum*

**Generic Parameters:**
- 'a

**Variants:**
- `FontRef(FontRefData<'a>)`
- `FontInstance(&'a crate::font::FontInstance, BasicFontMetrics)`



## harfrust::hb::face::FontRefData

*Struct*

**Generic Parameters:**
- 'a



## harfrust::hb::face::GlyphExtents

*Struct*

Glyph ink extents in font units.

This matches HarfBuzz's glyph extents layout and semantics.

**Fields:**
- `x_bearing: i32` - Horizontal bearing from glyph origin to the left side of the ink box.
- `y_bearing: i32` - Vertical bearing from glyph origin to the top of the ink box.
- `width: i32` - Width of the glyph ink box.
- `height: i32` - Height of the glyph ink box.

**Traits:** Pod, Zeroable, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## harfrust::hb::face::ShapeOptions

*Struct*

Options which can be used to configure shaping.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new() -> Self` - Creates a default set of shape options ready for configuration.
- `fn plan(self: Self, plan: Option<&'a ShapePlan>) -> Self` - Sets the plan to use for shaping.
- `fn scale(self: Self, scale: Option<i32>) -> Self` - Sets the scale factor to use during shaping.
- `fn scale_separate(self: Self, scale: Option<(i32, i32)>) -> Self` - Sets separate x- and y-scale factors to use during shaping.
- `fn point_size(self: Self, point_size: Option<f32>) -> Self` - Sets the size used for application of the tracking table.
- `fn features(self: Self, features: &'a [Feature]) -> Self` - Sets the features to apply during shaping.
- `fn font_funcs(self: Self, funcs: Option<&'a  mut dyn FontFuncs>) -> Self` - Sets optional font functions used for shaping.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## harfrust::hb::face::ShaperBuilder

*Struct*

Builder type for constructing a [`Shaper`](crate::Shaper).

**Generic Parameters:**
- 'a

**Methods:**

- `fn instance(self: Self, instance: Option<&'a ShaperInstance>) -> Self` - Sets an optional instance for the shaper.
- `fn build(self: Self) -> crate::Shaper<'a>` - Builds the shaper with the current configuration.



## harfrust::hb::face::ShaperData

*Struct*

Data required for shaping with a single font.

**Methods:**

- `fn new(font: &FontRef) -> Self` - Creates new cached shaper data for the given font.
- `fn shaper<'a>(self: &'a Self, font: &FontRef<'a>) -> ShaperBuilder<'a>` - Returns a builder for constructing a new shaper with the given



## harfrust::hb::face::ShaperInstance

*Struct*

An instance of a variable font.

**Methods:**

- `fn from_variations<V>(font: &FontRef, variations: V) -> Self` - Creates a new shaper instance for the given font from the specified
- `fn from_coords<impl IntoIterator<Item = NormalizedCoord>>(font: &FontRef, coords: impl Trait) -> Self` - Creates a new shaper instance for the given font from the specified
- `fn from_named_instance(font: &FontRef, index: usize) -> Self` - Creates a new shaper instance for the given font using the variation
- `fn coords(self: &Self) -> &[F2Dot14]` - Returns the underlying set of normalized coordinates.
- `fn set_variations<V>(self: & mut Self, font: &FontRef, variations: V)` - Resets the instance for the given font and variation settings.
- `fn set_coords<impl IntoIterator<Item = F2Dot14>>(self: & mut Self, font: &FontRef, coords: impl Trait)` - Resets the instance for the given font and normalized coordinates.
- `fn set_named_instance(self: & mut Self, font: &FontRef, index: usize)` - Resets the instance for the given font using the variation

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## harfrust::hb::face::hb_font_t

*Struct*

A configured shaper.

**Generic Parameters:**
- 'a

**Methods:**

- `fn units_per_em(self: &Self) -> i32` - Returns font's units per EM.
- `fn coords(self: &Self) -> &'a [NormalizedCoord]` - Returns the currently active normalized coordinates.
- `fn shape(self: &Self, buffer: UnicodeBuffer, options: ShapeOptions) -> GlyphBuffer` - Shapes the buffer content using provided options.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



