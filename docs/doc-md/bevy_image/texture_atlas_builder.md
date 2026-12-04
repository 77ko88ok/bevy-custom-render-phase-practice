**bevy_image > texture_atlas_builder**

# Module: texture_atlas_builder

## Contents

**Structs**

- [`TextureAtlasBuilder`](#textureatlasbuilder) - A builder which is used to create a texture atlas from many individual

**Enums**

- [`TextureAtlasBuilderError`](#textureatlasbuildererror) - Errors returned by [`TextureAtlasBuilder`].

**Type Aliases**

- [`TextureAtlasBuilderResult`](#textureatlasbuilderresult) - The [`Result`] type used by [`TextureAtlasBuilder`].

---

## bevy_image::texture_atlas_builder::TextureAtlasBuilder

*Struct*

A builder which is used to create a texture atlas from many individual
sprites.

**Generic Parameters:**
- 'a

**Methods:**

- `fn initial_size(self: & mut Self, size: UVec2) -> & mut Self` - Sets the initial size of the atlas in pixels.
- `fn max_size(self: & mut Self, size: UVec2) -> & mut Self` - Sets the max size of the atlas in pixels.
- `fn format(self: & mut Self, format: TextureFormat) -> & mut Self` - Sets the texture format for textures in the atlas.
- `fn auto_format_conversion(self: & mut Self, auto_format_conversion: bool) -> & mut Self` - Control whether the added texture should be converted to the atlas format, if different.
- `fn add_texture(self: & mut Self, image_id: Option<AssetId<Image>>, texture: &'a Image) -> & mut Self` - Adds a texture to be copied to the texture atlas.
- `fn padding(self: & mut Self, padding: UVec2) -> & mut Self` - Sets the amount of padding in pixels to add between the textures in the texture atlas.
- `fn build(self: & mut Self) -> TextureAtlasBuilderResult<(TextureAtlasLayout, TextureAtlasSources, Image)>` - Consumes the builder, and returns the newly created texture atlas and

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_image::texture_atlas_builder::TextureAtlasBuilderError

*Enum*

Errors returned by [`TextureAtlasBuilder`].

**Variants:**
- `NotEnoughSpace` - The atlas texture wasn't large enough to fit the texture
- `WrongFormat` - Attempted to add a texture with a different format
- `UninitializedAtlas` - Attempted to add a texture to an uninitialized atlas
- `UninitializedSourceTexture` - Attempted to add an uninitialized texture to an atlas
- `TextureAccess(crate::TextureAccessError)` - A texture access error occurred

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: TextureAccessError) -> Self`



## bevy_image::texture_atlas_builder::TextureAtlasBuilderResult

*Type Alias*: `Result<T, TextureAtlasBuilderError>`

The [`Result`] type used by [`TextureAtlasBuilder`].



