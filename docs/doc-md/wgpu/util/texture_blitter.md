**wgpu > util > texture_blitter**

# Module: util::texture_blitter

## Contents

**Structs**

- [`TextureBlitter`](#textureblitter) - Texture Blitting (Copying) Utility
- [`TextureBlitterBuilder`](#textureblitterbuilder) - A builder for the [`TextureBlitter`] utility.

---

## wgpu::util::texture_blitter::TextureBlitter

*Struct*

Texture Blitting (Copying) Utility

Use this if you want to just render/copy texture A to texture B where [`CommandEncoder::copy_texture_to_texture`] would not work because:
- Textures are in incompatible formats.
- Textures are of different sizes.
- Your copy destination is the surface texture and does not have the `COPY_DST` usage.

**Methods:**

- `fn new(device: &Device, format: TextureFormat) -> Self` - Returns a [`TextureBlitter`] with default settings.
- `fn copy(self: &Self, device: &Device, encoder: & mut CommandEncoder, source: &TextureView, target: &TextureView)` - Copies the data from the source [`TextureView`] to the target [`TextureView`]

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu::util::texture_blitter::TextureBlitterBuilder

*Struct*

A builder for the [`TextureBlitter`] utility.
If you want the default [`TextureBlitter`] use [`TextureBlitter::new`] instead.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(device: &'a Device, format: TextureFormat) -> Self` - Returns a new [`TextureBlitterBuilder`]
- `fn sample_type(self: Self, sample_type: FilterMode) -> Self` - Sets the [`Sampler`] Filtering Mode
- `fn blend_state(self: Self, blend_state: BlendState) -> Self` - Sets the [`BlendState`] that is used.
- `fn build(self: Self) -> TextureBlitter` - Returns a new [`TextureBlitter`] with given settings.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



