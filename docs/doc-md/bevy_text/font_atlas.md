**bevy_text > font_atlas**

# Module: font_atlas

## Contents

**Structs**

- [`FontAtlas`](#fontatlas) - Rasterized glyphs are cached, stored in, and retrieved from, a `FontAtlas`.
- [`GlyphCacheKey`](#glyphcachekey) - Key identifying a glyph

**Functions**

- [`add_glyph_to_atlas`](#add_glyph_to_atlas) - Adds the given subpixel-offset glyph to the given font atlases
- [`get_glyph_atlas_info`](#get_glyph_atlas_info) - Generates the [`GlyphAtlasInfo`] for the given subpixel-offset glyph.
- [`get_outlined_glyph_texture`](#get_outlined_glyph_texture) - Get the texture of the glyph as a rendered image, and its offset

---

## bevy_text::font_atlas::FontAtlas

*Struct*

Rasterized glyphs are cached, stored in, and retrieved from, a `FontAtlas`.

A `FontAtlas` contains one or more textures, each of which contains one or more glyphs packed into them.

A [`FontAtlasSet`](crate::FontAtlasSet) contains a `FontAtlas` for each font size in the same font face.

For the same font face and font size, a glyph will be rasterized differently for different subpixel offsets.
In practice, ranges of subpixel offsets are grouped into subpixel bins to limit the number of rasterized glyphs,
providing a trade-off between visual quality and performance.

A [`GlyphCacheKey`] encodes all of the information of a subpixel-offset glyph and is used to
find that glyphs raster in a [`TextureAtlas`] through its corresponding [`GlyphAtlasLocation`].

**Fields:**
- `dynamic_texture_atlas_builder: DynamicTextureAtlasBuilder` - Used to update the [`TextureAtlasLayout`].
- `glyph_to_atlas_index: bevy_platform::collections::HashMap<GlyphCacheKey, crate::GlyphAtlasLocation>` - A mapping between subpixel-offset glyphs and their [`GlyphAtlasLocation`].
- `texture_atlas: TextureAtlasLayout` - The layout for the font atlas.
- `texture: bevy_asset::Handle<Image>` - The texture where this font atlas is located

**Methods:**

- `fn new(textures: & mut Assets<Image>, size: UVec2, font_smoothing: FontSmoothing) -> FontAtlas` - Create a new [`FontAtlas`] with the given size, adding it to the appropriate asset collections.
- `fn get_glyph_index(self: &Self, cache_key: GlyphCacheKey) -> Option<GlyphAtlasLocation>` - Get the [`GlyphAtlasLocation`] for a subpixel-offset glyph.
- `fn has_glyph(self: &Self, cache_key: GlyphCacheKey) -> bool` - Checks if the given subpixel-offset glyph is contained in this [`FontAtlas`].
- `fn add_glyph(self: & mut Self, textures: & mut Assets<Image>, key: GlyphCacheKey, texture: &Image, offset: Vec2, is_alpha_mask: bool) -> Result<(), TextError>` - Add a glyph to the atlas, updating both its texture and layout.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## bevy_text::font_atlas::GlyphCacheKey

*Struct*

Key identifying a glyph

**Fields:**
- `glyph_id: u16` - Id used to look up the glyph

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_text::font_atlas::add_glyph_to_atlas

*Function*

Adds the given subpixel-offset glyph to the given font atlases

```rust
fn add_glyph_to_atlas(font_atlases: & mut Vec<FontAtlas>, textures: & mut bevy_asset::Assets<Image>, scaler: & mut swash::scale::Scaler, font_smoothing: crate::FontSmoothing, glyph_id: u16) -> Result<crate::GlyphAtlasInfo, crate::TextError>
```



## bevy_text::font_atlas::get_glyph_atlas_info

*Function*

Generates the [`GlyphAtlasInfo`] for the given subpixel-offset glyph.

```rust
fn get_glyph_atlas_info(font_atlases: & mut [FontAtlas], cache_key: GlyphCacheKey) -> Option<crate::GlyphAtlasInfo>
```



## bevy_text::font_atlas::get_outlined_glyph_texture

*Function*

Get the texture of the glyph as a rendered image, and its offset

```rust
fn get_outlined_glyph_texture(scaler: & mut swash::scale::Scaler, glyph_id: u16, font_smoothing: crate::FontSmoothing) -> Result<(Image, bevy_math::Vec2, bool), crate::TextError>
```



