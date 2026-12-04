**wgpu > api > texture**

# Module: api::texture

## Contents

**Structs**

- [`Texture`](#texture) - Handle to a texture on the GPU.

**Type Aliases**

- [`TextureDescriptor`](#texturedescriptor) - Describes a [`Texture`].

---

## wgpu::api::texture::Texture

*Struct*

Handle to a texture on the GPU.

It can be created with [`Device::create_texture`].

Corresponds to [WebGPU `GPUTexture`](https://gpuweb.github.io/gpuweb/#texture-interface).

**Methods:**

- `fn as_hal<A>(self: &Self) -> Option<impl Trait>` - Get the [`wgpu_hal`] texture from this `Texture`.
- `fn create_view(self: &Self, desc: &TextureViewDescriptor) -> TextureView` - Creates a view of this texture, specifying an interpretation of its texels and
- `fn destroy(self: &Self)` - Destroy the associated native resources as soon as possible.
- `fn as_image_copy(self: &Self) -> TexelCopyTextureInfo` - Make an `TexelCopyTextureInfo` representing the whole texture.
- `fn size(self: &Self) -> Extent3d` - Returns the size of this `Texture`.
- `fn width(self: &Self) -> u32` - Returns the width of this `Texture`.
- `fn height(self: &Self) -> u32` - Returns the height of this `Texture`.
- `fn depth_or_array_layers(self: &Self) -> u32` - Returns the depth or layer count of this `Texture`.
- `fn mip_level_count(self: &Self) -> u32` - Returns the mip_level_count of this `Texture`.
- `fn sample_count(self: &Self) -> u32` - Returns the sample_count of this `Texture`.
- `fn dimension(self: &Self) -> TextureDimension` - Returns the dimension of this `Texture`.
- `fn format(self: &Self) -> TextureFormat` - Returns the format of this `Texture`.
- `fn usage(self: &Self) -> TextureUsages` - Returns the allowed usages of this `Texture`.

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu::api::texture::TextureDescriptor

*Type Alias*: `wgt::TextureDescriptor<Label<'a>, &'a [TextureFormat]>`

Describes a [`Texture`].

For use with [`Device::create_texture`].

Corresponds to [WebGPU `GPUTextureDescriptor`](
https://gpuweb.github.io/gpuweb/#dictdef-gputexturedescriptor).



