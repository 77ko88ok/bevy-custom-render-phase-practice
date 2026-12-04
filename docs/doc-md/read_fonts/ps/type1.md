**read_fonts > ps > type1**

# Module: ps::type1

## Contents

**Structs**

- [`Encoding`](#encoding) - Associates character codes with glyph names and ids.
- [`Type1Font`](#type1font) - A Type1 font.

---

## read_fonts::ps::type1::Encoding

*Struct*

Associates character codes with glyph names and ids.

**Generic Parameters:**
- 'a

**Methods:**

- `fn predefined(self: &Self) -> Option<PredefinedEncoding>` - Returns the predefined encoding, if any.
- `fn glyph_name(self: &Self, code: u8) -> Option<&'a str>` - Returns the glyph name for the given character code.
- `fn map(self: &Self, code: u8) -> Option<GlyphId>` - Maps a character code to a glyph identifier.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::ps::type1::Type1Font

*Struct*

A Type1 font.

**Methods:**

- `fn new(data: &[u8]) -> Result<Self, Error>` - Creates a new Type1 font from the given data.
- `fn name(self: &Self) -> Option<&str>` - Returns the PostScript name.
- `fn full_name(self: &Self) -> Option<&str>` - Returns the full font name.
- `fn family_name(self: &Self) -> Option<&str>` - Returns the font family name.
- `fn weight(self: &Self) -> Option<&str>` - Returns the weight or style name.
- `fn italic_angle(self: &Self) -> i32` - Returns the italic angle.
- `fn is_fixed_pitch(self: &Self) -> bool` - Returns true if the glyphs in this font have the same width.
- `fn underline_position(self: &Self) -> i32` - Returns the position of the top of an underline decoration.
- `fn underline_thickness(self: &Self) -> i32` - Returns the suggested size for an underline decoration.
- `fn bbox(self: &Self) -> BoundingBox<Fixed>` - Returns the font bounding box.
- `fn num_glyphs(self: &Self) -> u32` - Returns the number of glyphs in the Type1 font.
- `fn upem(self: &Self) -> i32` - Returns the units per em.
- `fn matrix(self: &Self) -> FontMatrix` - Returns the top level font matrix.
- `fn transform(self: &Self, ppem: Option<f32>) -> Transform` - Returns the appropriate transform for adjusting points and metrics.
- `fn encoding(self: &Self) -> Option<Encoding>` - Returns the character encoding.
- `fn unicode_charmap(self: &Self) -> &Charmap` - Returns the Unicode charmap for this font.
- `fn glyph_name(self: &Self, gid: GlyphId) -> Option<&str>` - Returns the glyph name for the given id.
- `fn glyph_names(self: &Self) -> impl Trait` - Returns an iterator over the pairs of glyph ids and associated names in
- `fn remapped_gid(self: &Self, original_gid: GlyphId) -> GlyphId` - Given a glyph identifier in the original glyph order, returns the
- `fn evaluate_charstring<impl CommandSink>(self: &Self, gid: GlyphId, sink: & mut impl Trait) -> Result<Option<Fixed>, Error>` - Evaluates the charstring for the requested glyph and sends the results
- `fn draw<impl OutlinePen>(self: &Self, gid: GlyphId, ppem: Option<f32>, pen: & mut impl Trait) -> Result<Option<f32>, Error>` - Draws the glyph with an optional size in ppem to the given pen.

**Trait Implementations:**

- **CharstringContext**
  - `fn kind(self: &Self) -> CharstringKind`
  - `fn seac_components(self: &Self, base_code: i32, accent_code: i32) -> Result<[&[u8]; 2], Error>`
  - `fn subr(self: &Self, index: i32) -> Result<&[u8], Error>`
  - `fn global_subr(self: &Self, _index: i32) -> Result<&[u8], Error>`
  - `fn weight_vector(self: &Self) -> &[Fixed]`



