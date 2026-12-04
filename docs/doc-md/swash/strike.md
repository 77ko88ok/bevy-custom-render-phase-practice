**swash > strike**

# Module: strike

## Contents

**Structs**

- [`BitmapStrike`](#bitmapstrike) - Collection of bitmaps of a specific size and format.
- [`BitmapStrikes`](#bitmapstrikes) - Iterator over a collection of bitmap strikes.
- [`BitmapStrikesProxy`](#bitmapstrikesproxy) - Proxy for rematerializing strike collections.

---

## swash::strike::BitmapStrike

*Struct*

Collection of bitmaps of a specific size and format.

**Generic Parameters:**
- 'a

**Methods:**

- `fn ppi(self: &Self) -> u16` - Returns the device pixel density for which the strike was designed.
- `fn bit_depth(self: &Self) -> u8` - Returns the bit depth of the strike.
- `fn ppem(self: &Self) -> u16` - Returns the size of the strike in pixels per em.
- `fn contains(self: &Self, glyph_id: GlyphId) -> bool` - Returns true if the specified glyph is covered by the strike.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## swash::strike::BitmapStrikes

*Struct*

Iterator over a collection of bitmap strikes.

**Generic Parameters:**
- 'a

**Methods:**

- `fn find_by_nearest_ppem(self: &Self, ppem: u16, glyph_id: GlyphId) -> Option<BitmapStrike<'a>>` - Searches for a strike that matches the specified size and glyph
- `fn find_by_exact_ppem(self: &Self, ppem: u16, glyph_id: GlyphId) -> Option<BitmapStrike<'a>>` - Searches for a strike that exactly matches the specified size and glyph
- `fn find_by_largest_ppem(self: &Self, glyph_id: GlyphId) -> Option<BitmapStrike<'a>>` - Searches for a strike with the largest size that contains the specified

**Traits:** Copy

**Trait Implementations:**

- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Iterator**
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## swash::strike::BitmapStrikesProxy

*Struct*

Proxy for rematerializing strike collections.

**Methods:**

- `fn from_font<'a>(font: &FontRef<'a>) -> Self` - Creates strike collection proxy from the specified font.
- `fn has_alpha(self: &Self) -> bool` - Returns true if the font has alpha bitmap strikes.
- `fn has_color(self: &Self) -> bool` - Returns true if the font has color bitmap strikes.
- `fn materialize_alpha<'a>(self: &Self, font: &FontRef<'a>) -> BitmapStrikes<'a>` - Materializes an alpha strike iterator for the specified font. This
- `fn materialize_color<'a>(self: &Self, font: &FontRef<'a>) -> BitmapStrikes<'a>` - Materializes a color strike iterator for the specified font. This

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



