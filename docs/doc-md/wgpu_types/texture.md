**wgpu_types > texture**

# Module: texture

## Contents

**Structs**

- [`ImageSubresourceRange`](#imagesubresourcerange) - Subresource range within an image
- [`SamplerDescriptor`](#samplerdescriptor) - Describes a `Sampler`.
- [`TexelCopyBufferInfo`](#texelcopybufferinfo) - View of a buffer which can be used to copy to/from a texture.
- [`TexelCopyBufferLayout`](#texelcopybufferlayout) - Layout of a texture in a buffer's memory.
- [`TexelCopyTextureInfo`](#texelcopytextureinfo) - View of a texture which can be used to copy to/from a buffer/texture.
- [`TextureDescriptor`](#texturedescriptor) - Describes a [`Texture`](../wgpu/struct.Texture.html).
- [`TextureSelector`](#textureselector) - Specifies a particular set of subresources in a texture.
- [`TextureTransition`](#texturetransition) - A texture transition for use with `CommandEncoder::transition_resources`.
- [`TextureUsages`](#textureusages) - Different ways that you can use a texture.
- [`TextureUses`](#textureuses) - Similar to `TextureUsages`, but used only for `CommandEncoder::transition_resources`.
- [`TextureViewDescriptor`](#textureviewdescriptor) - Describes a [`TextureView`].

**Enums**

- [`AddressMode`](#addressmode) - How edges should be handled in texture addressing.
- [`FilterMode`](#filtermode) - Texel mixing mode when sampling between texels.
- [`MipmapFilterMode`](#mipmapfiltermode) - Texel mixing mode when sampling between texels.
- [`SamplerBorderColor`](#samplerbordercolor) - Color variation to use when sampler addressing mode is [`AddressMode::ClampToBorder`]
- [`StorageTextureAccess`](#storagetextureaccess) - Specific type of a sample in a texture binding.
- [`TextureAspect`](#textureaspect) - Selects a subset of the data a [`Texture`] holds.
- [`TextureDataOrder`](#texturedataorder) - Order in which texture data is laid out in memory.
- [`TextureDimension`](#texturedimension) - Dimensionality of a texture.
- [`TextureSampleType`](#texturesampletype) - Specific type of a sample in a texture binding.
- [`TextureViewDimension`](#textureviewdimension) - Dimensions of a particular texture view.

---

## wgpu_types::texture::AddressMode

*Enum*

How edges should be handled in texture addressing.

Corresponds to [WebGPU `GPUAddressMode`](
https://gpuweb.github.io/gpuweb/#enumdef-gpuaddressmode).

**Variants:**
- `ClampToEdge` - Clamp the value to the edge of the texture
- `Repeat` - Repeat the texture in a tiling fashion
- `MirrorRepeat` - Repeat the texture, mirroring it every repeat
- `ClampToBorder` - Clamp the value to the border of the texture

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_types::texture::FilterMode

*Enum*

Texel mixing mode when sampling between texels.

Corresponds to [WebGPU `GPUFilterMode`](
https://gpuweb.github.io/gpuweb/#enumdef-gpufiltermode).

**Variants:**
- `Nearest` - Nearest neighbor sampling.
- `Linear` - Linear Interpolation

**Traits:** Copy, Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_types::texture::ImageSubresourceRange

*Struct*

Subresource range within an image

**Fields:**
- `aspect: TextureAspect` - Aspect of the texture. Color textures must be [`TextureAspect::All`][TAA].
- `base_mip_level: u32` - Base mip level.
- `mip_level_count: Option<u32>` - Mip level count.
- `base_array_layer: u32` - Base array layer.
- `array_layer_count: Option<u32>` - Layer count.

**Methods:**

- `fn is_full_resource(self: &Self, format: TextureFormat, mip_levels: u32, array_layers: u32) -> bool` - Returns if the given range represents a full resource, with a texture of the given
- `fn mip_range(self: &Self, mip_level_count: u32) -> Range<u32>` - Returns the mip level range of a subresource range describes for a specific texture.
- `fn layer_range(self: &Self, array_layer_count: u32) -> Range<u32>` - Returns the layer range of a subresource range describes for a specific texture.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`



## wgpu_types::texture::MipmapFilterMode

*Enum*

Texel mixing mode when sampling between texels.

Corresponds to [WebGPU `GPUMipmapFilterMode`](
https://gpuweb.github.io/gpuweb/#enumdef-gpumipmapfiltermode).

**Variants:**
- `Nearest` - Nearest neighbor sampling.
- `Linear` - Linear Interpolation

**Traits:** Copy, Eq

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## wgpu_types::texture::SamplerBorderColor

*Enum*

Color variation to use when sampler addressing mode is [`AddressMode::ClampToBorder`]

**Variants:**
- `TransparentBlack` - [0, 0, 0, 0]
- `OpaqueBlack` - [0, 0, 0, 1]
- `OpaqueWhite` - [1, 1, 1, 1]
- `Zero` - On the Metal backend, this is equivalent to `TransparentBlack` for

**Traits:** Copy, Eq

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_types::texture::SamplerDescriptor

*Struct*

Describes a `Sampler`.

For use with `Device::create_sampler`.

Corresponds to [WebGPU `GPUSamplerDescriptor`](
https://gpuweb.github.io/gpuweb/#dictdef-gpusamplerdescriptor).

**Generic Parameters:**
- L

**Fields:**
- `label: L` - Debug label of the sampler. This will show up in graphics debuggers for easy identification.
- `address_mode_u: AddressMode` - How to deal with out of bounds accesses in the u (i.e. x) direction
- `address_mode_v: AddressMode` - How to deal with out of bounds accesses in the v (i.e. y) direction
- `address_mode_w: AddressMode` - How to deal with out of bounds accesses in the w (i.e. z) direction
- `mag_filter: FilterMode` - How to filter the texture when it needs to be magnified (made larger)
- `min_filter: FilterMode` - How to filter the texture when it needs to be minified (made smaller)
- `mipmap_filter: MipmapFilterMode` - How to filter between mip map levels
- `lod_min_clamp: f32` - Minimum level of detail (i.e. mip level) to use
- `lod_max_clamp: f32` - Maximum level of detail (i.e. mip level) to use
- `compare: Option<crate::CompareFunction>` - If this is enabled, this is a comparison sampler using the given comparison function.
- `anisotropy_clamp: u16` - Must be at least 1. If this is not 1, all filter modes must be linear.
- `border_color: Option<SamplerBorderColor>` - Border color to use when `address_mode` is [`AddressMode::ClampToBorder`]

**Methods:**

- `fn map_label<'a, K, impl FnOnce(&'a L) -> K>(self: &'a Self, fun: impl Trait) -> SamplerDescriptor<K>` - Takes a closure and maps the label of the sampler descriptor into another.

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Default**
  - `fn default() -> Self`



## wgpu_types::texture::StorageTextureAccess

*Enum*

Specific type of a sample in a texture binding.

For use in [`BindingType::StorageTexture`].

Corresponds to [WebGPU `GPUStorageTextureAccess`](
https://gpuweb.github.io/gpuweb/#enumdef-gpustoragetextureaccess).

**Variants:**
- `WriteOnly` - The texture can only be written in the shader and it:
- `ReadOnly` - The texture can only be read in the shader and it must be annotated with `read` (WGSL) or
- `ReadWrite` - The texture can be both read and written in the shader and must be annotated with
- `Atomic` - The texture can be both read and written in the shader via atomics and must be annotated

**Traits:** Copy, Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## wgpu_types::texture::TexelCopyBufferInfo

*Struct*

View of a buffer which can be used to copy to/from a texture.

Corresponds to [WebGPU `GPUTexelCopyBufferInfo`](
https://gpuweb.github.io/gpuweb/#dictdef-gpuimagecopybuffer).

**Generic Parameters:**
- B

**Fields:**
- `buffer: B` - The buffer to be copied to/from.
- `layout: TexelCopyBufferLayout` - The layout of the texture data in this buffer.

**Traits:** Copy

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_types::texture::TexelCopyBufferLayout

*Struct*

Layout of a texture in a buffer's memory.

The bytes per row and rows per image can be hard to figure out so here are some examples:

| Resolution | Format | Bytes per block | Pixels per block | Bytes per row                          | Rows per image               |
|------------|--------|-----------------|------------------|----------------------------------------|------------------------------|
| 256x256    | RGBA8  | 4               | 1 * 1 * 1        | 256 * 4 = Some(1024)                   | None                         |
| 32x16x8    | RGBA8  | 4               | 1 * 1 * 1        | 32 * 4 = 128 padded to 256 = Some(256) | None                         |
| 256x256    | BC3    | 16              | 4 * 4 * 1        | 16 * (256 / 4) = 1024 = Some(1024)     | None                         |
| 64x64x8    | BC3    | 16              | 4 * 4 * 1        | 16 * (64 / 4) = 256 = Some(256)        | 64 / 4 = 16 = Some(16)       |

Corresponds to [WebGPU `GPUTexelCopyBufferLayout`](
https://gpuweb.github.io/gpuweb/#dictdef-gpuimagedatalayout).

**Fields:**
- `offset: crate::BufferAddress` - Offset into the buffer that is the start of the texture. Must be a multiple of texture block size.
- `bytes_per_row: Option<u32>` - Bytes per "row" in an image.
- `rows_per_image: Option<u32>` - "Rows" that make up a single "image".

**Traits:** Copy

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## wgpu_types::texture::TexelCopyTextureInfo

*Struct*

View of a texture which can be used to copy to/from a buffer/texture.

Corresponds to [WebGPU `GPUTexelCopyTextureInfo`](
https://gpuweb.github.io/gpuweb/#dictdef-gpuimagecopytexture).

**Generic Parameters:**
- T

**Fields:**
- `texture: T` - The texture to be copied to/from.
- `mip_level: u32` - The target mip level of the texture.
- `origin: crate::Origin3d` - The base texel of the texture in the selected `mip_level`. Together
- `aspect: TextureAspect` - The copy aspect.

**Methods:**

- `fn to_tagged(self: Self, color_space: PredefinedColorSpace, premultiplied_alpha: bool) -> CopyExternalImageDestInfo<T>` - Adds color space and premultiplied alpha information to make this

**Traits:** Copy

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::texture::TextureAspect

*Enum*

Selects a subset of the data a [`Texture`] holds.

Used in [texture views](TextureViewDescriptor) and
[texture copy operations](TexelCopyTextureInfo).

Corresponds to [WebGPU `GPUTextureAspect`](
https://gpuweb.github.io/gpuweb/#enumdef-gputextureaspect).

[`Texture`]: ../wgpu/struct.Texture.html

**Variants:**
- `All` - Depth, Stencil, and Color.
- `StencilOnly` - Stencil.
- `DepthOnly` - Depth.
- `Plane0` - Plane 0.
- `Plane1` - Plane 1.
- `Plane2` - Plane 2.

**Methods:**

- `fn from_plane(plane: u32) -> Option<Self>` - Returns the texture aspect for a given plane.
- `fn to_plane(self: &Self) -> Option<u32>` - Returns the plane for a given texture aspect.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_types::texture::TextureDataOrder

*Enum*

Order in which texture data is laid out in memory.

**Variants:**
- `LayerMajor` - The texture is laid out densely in memory as:
- `MipMajor` - The texture is laid out densely in memory as:

**Traits:** Copy, Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## wgpu_types::texture::TextureDescriptor

*Struct*

Describes a [`Texture`](../wgpu/struct.Texture.html).

Corresponds to [WebGPU `GPUTextureDescriptor`](
https://gpuweb.github.io/gpuweb/#dictdef-gputexturedescriptor).

**Generic Parameters:**
- L
- V

**Fields:**
- `label: L` - Debug label of the texture. This will show up in graphics debuggers for easy identification.
- `size: crate::Extent3d` - Size of the texture. All components must be greater than zero. For a
- `mip_level_count: u32` - Mip count of texture. For a texture with no extra mips, this must be 1.
- `sample_count: u32` - Sample count of texture. If this is not 1, texture must have [`BindingType::Texture::multisampled`] set to true.
- `dimension: TextureDimension` - Dimensions of the texture.
- `format: TextureFormat` - Format of the texture.
- `usage: TextureUsages` - Allowed usages of the texture. If used in other ways, the operation will panic.
- `view_formats: V` - Specifies what view formats will be allowed when calling `Texture::create_view` on this texture.

**Methods:**

- `fn map_label<'a, K, impl FnOnce(&'a L) -> K>(self: &'a Self, fun: impl Trait) -> TextureDescriptor<K, V>` - Takes a closure and maps the label of the texture descriptor into another.
- `fn map_label_and_view_formats<'a, K, M, impl FnOnce(&'a L) -> K, impl FnOnce(&'a V) -> M>(self: &'a Self, l_fun: impl Trait, v_fun: impl Trait) -> TextureDescriptor<K, M>` - Maps the label and view formats of the texture descriptor into another.
- `fn mip_level_size(self: &Self, level: u32) -> Option<Extent3d>` - Calculates the extent at a given mip level.
- `fn array_layer_count(self: &Self) -> u32` - Returns the number of array layers.

**Traits:** Eq

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## wgpu_types::texture::TextureDimension

*Enum*

Dimensionality of a texture.

Corresponds to [WebGPU `GPUTextureDimension`](
https://gpuweb.github.io/gpuweb/#enumdef-gputexturedimension).

**Variants:**
- `D1` - 1D texture
- `D2` - 2D texture
- `D3` - 3D texture

**Traits:** Copy, Eq

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::texture::TextureSampleType

*Enum*

Specific type of a sample in a texture binding.

Corresponds to [WebGPU `GPUTextureSampleType`](
https://gpuweb.github.io/gpuweb/#enumdef-gputexturesampletype).

**Variants:**
- `Float{ filterable: bool }` - Sampling returns floats.
- `Depth` - Sampling does the depth reference comparison.
- `Sint` - Sampling returns signed integers.
- `Uint` - Sampling returns unsigned integers.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



## wgpu_types::texture::TextureSelector

*Struct*

Specifies a particular set of subresources in a texture.

**Fields:**
- `mips: core::ops::Range<u32>` - Range of mips to use.
- `layers: core::ops::Range<u32>` - Range of layers to use.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



## wgpu_types::texture::TextureTransition

*Struct*

A texture transition for use with `CommandEncoder::transition_resources`.

**Generic Parameters:**
- T

**Fields:**
- `texture: T` - The texture to transition.
- `selector: Option<TextureSelector>` - An optional selector to transition only part of the texture.
- `state: TextureUses` - The new state to transition to.

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::texture::TextureUsages

*Struct*

Different ways that you can use a texture.

The usages determine what kind of memory the texture is allocated from and what
actions the texture can partake in.

Corresponds to [WebGPU `GPUTextureUsageFlags`](
https://gpuweb.github.io/gpuweb/#typedefdef-gputextureusageflags).

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<TextureUsages>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<TextureUsages>` - Yield a set of contained named flags values.

**Traits:** Copy, Eq, PublicFlags

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> TextureUsages`
  - `fn all_named() -> TextureUsages`
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: TextureUsages) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`



## wgpu_types::texture::TextureUses

*Struct*

Similar to `TextureUsages`, but used only for `CommandEncoder::transition_resources`.

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u16` - Get the underlying bits value.
- `fn from_bits(bits: u16) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u16) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u16) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<TextureUses>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<TextureUses>` - Yield a set of contained named flags values.

**Traits:** PublicFlags, Copy, Eq

**Trait Implementations:**

- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u16`
  - `fn from_bits_retain(bits: u16) -> TextureUses`
  - `fn all_named() -> TextureUses`
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: TextureUses) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).



## wgpu_types::texture::TextureViewDescriptor

*Struct*

Describes a [`TextureView`].

For use with [`Texture::create_view()`].

Corresponds to [WebGPU `GPUTextureViewDescriptor`](
https://gpuweb.github.io/gpuweb/#dictdef-gputextureviewdescriptor).

[`TextureView`]: ../wgpu/struct.TextureView.html
[`Texture::create_view()`]: ../wgpu/struct.Texture.html#method.create_view

**Generic Parameters:**
- L

**Fields:**
- `label: L` - Debug label of the texture view. This will show up in graphics debuggers for easy identification.
- `format: Option<TextureFormat>` - Format of the texture view. Either must be the same as the texture format or in the list
- `dimension: Option<TextureViewDimension>` - The dimension of the texture view. For 1D textures, this must be `D1`. For 2D textures it must be one of
- `usage: Option<TextureUsages>` - The allowed usage(s) for the texture view. Must be a subset of the usage flags of the texture.
- `aspect: TextureAspect` - Aspect of the texture. Color textures must be [`TextureAspect::All`].
- `base_mip_level: u32` - Base mip level.
- `mip_level_count: Option<u32>` - Mip level count.
- `base_array_layer: u32` - Base array layer.
- `array_layer_count: Option<u32>` - Layer count.

**Methods:**

- `fn map_label<'a, K, impl FnOnce(&'a L) -> K>(self: &'a Self, fun: impl Trait) -> TextureViewDescriptor<K>` - Takes a closure and maps the label of the texture view descriptor into another.

**Traits:** Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Default**
  - `fn default() -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::texture::TextureViewDimension

*Enum*

Dimensions of a particular texture view.

Corresponds to [WebGPU `GPUTextureViewDimension`](
https://gpuweb.github.io/gpuweb/#enumdef-gputextureviewdimension).

**Variants:**
- `D1` - A one dimensional texture. `texture_1d` in WGSL and `texture1D` in GLSL.
- `D2` - A two dimensional texture. `texture_2d` in WGSL and `texture2D` in GLSL.
- `D2Array` - A two dimensional array texture. `texture_2d_array` in WGSL and `texture2DArray` in GLSL.
- `Cube` - A cubemap texture. `texture_cube` in WGSL and `textureCube` in GLSL.
- `CubeArray` - A cubemap array texture. `texture_cube_array` in WGSL and `textureCubeArray` in GLSL.
- `D3` - A three dimensional texture. `texture_3d` in WGSL and `texture3D` in GLSL.

**Methods:**

- `fn compatible_texture_dimension(self: Self) -> TextureDimension` - Get the texture dimension required of this texture view dimension.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



