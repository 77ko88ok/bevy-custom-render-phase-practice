**bevy_text > font_atlas_set**

# Module: font_atlas_set

## Contents

**Structs**

- [`FontAtlasKey`](#fontatlaskey) - Identifies the font atlases for a particular font in [`FontAtlasSet`]
- [`FontAtlasSet`](#fontatlasset) - Set of rasterized fonts stored in [`FontAtlas`]es.

---

## bevy_text::font_atlas_set::FontAtlasKey

*Struct*

Identifies the font atlases for a particular font in [`FontAtlasSet`]

Allows an `f32` font size to be used as a key in a `HashMap`, by its binary representation.

**Fields:**
- `id: u32` - Font data id
- `index: u32` - Font data index
- `font_size_bits: u32` - Font size via `f32::to_bits`
- `variations_hash: u64` - Hash of normalized variation coords for this run.
- `hinting: crate::FontHinting` - Hinting
- `font_smoothing: crate::FontSmoothing` - Antialiasing method

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_text::font_atlas_set::FontAtlasSet

*Struct*

Set of rasterized fonts stored in [`FontAtlas`]es.

**Tuple Struct**: `()`

**Methods:**

- `fn has_glyph(self: &Self, cache_key: GlyphCacheKey, font_key: &FontAtlasKey) -> bool` - Checks whether the given subpixel-offset glyph is contained in any of the [`FontAtlas`]es for the font identified by the given [`FontAtlasKey`].
- `fn total_bytes(self: &Self, images: &Assets<Image>) -> u64` - Returns the total size in bytes of the image data for all fonts.
- `fn clear(self: & mut Self)` - Clear all font atlases

**Traits:** Resource

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



