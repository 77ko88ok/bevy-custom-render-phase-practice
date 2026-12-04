**bevy_image > dynamic_texture_atlas_builder**

# Module: dynamic_texture_atlas_builder

## Contents

**Structs**

- [`DynamicTextureAtlasBuilder`](#dynamictextureatlasbuilder) - Helper utility to update [`TextureAtlasLayout`] on the fly.

**Enums**

- [`DynamicTextureAtlasBuilderError`](#dynamictextureatlasbuildererror) - An error produced by [`DynamicTextureAtlasBuilder`] when trying to add a new

---

## bevy_image::dynamic_texture_atlas_builder::DynamicTextureAtlasBuilder

*Struct*

Helper utility to update [`TextureAtlasLayout`] on the fly.

Helpful in cases when texture is created procedurally,
e.g: in a font glyph [`TextureAtlasLayout`], only add the [`Image`] texture for letters to be rendered.

**Methods:**

- `fn new(size: UVec2, padding: u32) -> Self` - Create a new [`DynamicTextureAtlasBuilder`]
- `fn add_texture(self: & mut Self, atlas_layout: & mut TextureAtlasLayout, texture: &Image, atlas_texture: & mut Image) -> Result<usize, DynamicTextureAtlasBuilderError>` - Add a new texture to `atlas_layout`.



## bevy_image::dynamic_texture_atlas_builder::DynamicTextureAtlasBuilderError

*Enum*

An error produced by [`DynamicTextureAtlasBuilder`] when trying to add a new
texture to a [`TextureAtlasLayout`].

**Variants:**
- `FailedToAllocateSpace` - Unable to allocate space within the atlas for the new texture
- `UninitializedAtlas` - Attempted to add a texture to an uninitialized atlas
- `UninitializedSourceTexture` - Attempted to add an uninitialized texture to an atlas
- `TextureAccess(crate::TextureAccessError)` - A texture access error occurred

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: TextureAccessError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



