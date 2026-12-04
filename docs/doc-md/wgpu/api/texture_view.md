**wgpu > api > texture_view**

# Module: api::texture_view

## Contents

**Structs**

- [`TextureView`](#textureview) - Handle to a texture view.

**Type Aliases**

- [`TextureViewDescriptor`](#textureviewdescriptor) - Describes a [`TextureView`].

---

## wgpu::api::texture_view::TextureView

*Struct*

Handle to a texture view.

A `TextureView` object refers to a [`Texture`], or a subset of its layers and mip levels, and
specifies an interpretation of the texture’s texels, which is needed to use a texture as a
binding in a [`BindGroup`] or as an attachment in a [`RenderPass`].
It can be created using [`Texture::create_view()`], which accepts a [`TextureViewDescriptor`]
specifying the properties of the view.

Corresponds to [WebGPU `GPUTextureView`](https://gpuweb.github.io/gpuweb/#gputextureview).

**Methods:**

- `fn texture(self: &Self) -> &Texture` - Returns the [`Texture`] that this `TextureView` refers to.
- `fn as_hal<A>(self: &Self) -> Option<impl Trait>` - Get the [`wgpu_hal`] texture view from this `TextureView`.

**Traits:** Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu::api::texture_view::TextureViewDescriptor

*Type Alias*: `wgt::TextureViewDescriptor<Label<'a>>`

Describes a [`TextureView`].

For use with [`Texture::create_view`].

Corresponds to [WebGPU `GPUTextureViewDescriptor`](
https://gpuweb.github.io/gpuweb/#dictdef-gputextureviewdescriptor).



