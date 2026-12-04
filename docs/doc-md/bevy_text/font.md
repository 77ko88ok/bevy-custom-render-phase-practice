**bevy_text > font**

# Module: font

## Contents

**Structs**

- [`Font`](#font) - An [`Asset`] that contains the data for a loaded font, if loaded as an asset.

**Functions**

- [`load_font_assets_into_font_collection`](#load_font_assets_into_font_collection) - Add new font assets to the internal font collection, and set any associated `TextFont`'s changed.

---

## bevy_text::font::Font

*Struct*

An [`Asset`] that contains the data for a loaded font, if loaded as an asset.

Loaded by [`FontLoader`](crate::FontLoader).

# A note on fonts

`Font` may differ from the everyday notion of what a "font" is.
A font *face* (e.g. Fira Sans Semibold Italic) is part of a font *family* (e.g. Fira Sans),
and is distinguished from other font faces in the same family
by its style (e.g. italic), its weight (e.g. bold) and its stretch (e.g. condensed).

Bevy currently loads a single font face as a single `Font` asset.

**Fields:**
- `data: parley::fontique::Blob<u8>` - Content of a font file as bytes
- `alias: String` - Alias used to identify the asset in the when referenced by handle.

**Methods:**

- `fn from_bytes(font_data: Vec<u8>) -> Font` - Creates a [`Font`] from bytes

**Traits:** Asset

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **VisitAssetDependencies**
  - `fn visit_dependencies<impl ::core::ops::FnMut(bevy_asset::UntypedAssetId)>(self: &Self, visit: & mut impl Trait)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_text::font::load_font_assets_into_font_collection

*Function*

Add new font assets to the internal font collection, and set any associated `TextFont`'s changed.
If any fonts are removed, the font collection is completely rebuilt, the generic families are remapped, and all `TextFont`s are set changed.

Font asset changes are track locally instead of waiting for asset events. Text layout also builds the atlas images, and waiting for asset events would
delay the image updates by a frame.

```rust
fn load_font_assets_into_font_collection(fonts: bevy_ecs::system::ResMut<bevy_asset::Assets<Font>>, loaded_fonts: bevy_ecs::system::Local<bevy_platform::collections::HashSet<bevy_asset::AssetId<Font>>>, font_cx: bevy_ecs::system::ResMut<crate::FontCx>, text_font_query: bevy_ecs::system::Query<& mut crate::TextFont>)
```



