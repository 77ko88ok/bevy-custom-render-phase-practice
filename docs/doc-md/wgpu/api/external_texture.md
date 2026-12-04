**wgpu > api > external_texture**

# Module: api::external_texture

## Contents

**Structs**

- [`ExternalTexture`](#externaltexture) - Handle to an external texture on the GPU.

**Type Aliases**

- [`ExternalTextureDescriptor`](#externaltexturedescriptor) - Describes an [`ExternalTexture`].

---

## wgpu::api::external_texture::ExternalTexture

*Struct*

Handle to an external texture on the GPU.

It can be created with [`Device::create_external_texture`].

Corresponds to [WebGPU `GPUExternalTexture`](https://gpuweb.github.io/gpuweb/#gpuexternaltexture).

**Methods:**

- `fn destroy(self: &Self)` - Destroy the associated native resources as soon as possible.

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



## wgpu::api::external_texture::ExternalTextureDescriptor

*Type Alias*: `wgt::ExternalTextureDescriptor<Label<'a>>`

Describes an [`ExternalTexture`].

For use with [`Device::create_external_texture`].

Corresponds to [WebGPU `GPUExternalTextureDescriptor`](
https://gpuweb.github.io/gpuweb/#dictdef-gpuexternaltexturedescriptor).



