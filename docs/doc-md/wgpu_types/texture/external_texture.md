**wgpu_types > texture > external_texture**

# Module: texture::external_texture

## Contents

**Structs**

- [`ExternalTextureDescriptor`](#externaltexturedescriptor) - Describes an [`ExternalTexture`](../wgpu/struct.ExternalTexture.html).
- [`ExternalTextureTransferFunction`](#externaltexturetransferfunction) - Parameters describing a gamma encoding transfer function in the form

**Enums**

- [`ExternalTextureFormat`](#externaltextureformat) - Format of an `ExternalTexture`. This indicates the number of underlying

---

## wgpu_types::texture::external_texture::ExternalTextureDescriptor

*Struct*

Describes an [`ExternalTexture`](../wgpu/struct.ExternalTexture.html).

Note that [`width`] and [`height`] are the values that should be returned by
size queries in shader code; they do not necessarily match the dimensions of
the underlying plane texture(s). As a special case, if `(width, height)` is
`(0, 0)`, the actual size of the first underlying plane should be used instead.

The size given by [`width`] and [`height`] must be consistent with
[`sample_transform`]: they should be the size in texels of the rectangle
covered by the square (0,0)..(1,1) after [`sample_transform`] has been applied
to it.

[`width`]: Self::width
[`height`]: Self::height
[`sample_transform`]: Self::sample_transform

Corresponds to [WebGPU `GPUExternalTextureDescriptor`](
https://gpuweb.github.io/gpuweb/#dictdef-gpuexternaltexturedescriptor).

**Generic Parameters:**
- L

**Fields:**
- `label: L` - Debug label of the external texture. This will show up in graphics
- `width: u32` - Width of the external texture.
- `height: u32` - Height of the external texture.
- `format: ExternalTextureFormat` - Format of the external texture.
- `yuv_conversion_matrix: [f32; 16]` - 4x4 column-major matrix with which to convert sampled YCbCr values
- `gamut_conversion_matrix: [f32; 9]` - 3x3 column-major matrix to transform linear RGB values in the source
- `src_transfer_function: ExternalTextureTransferFunction` - Transfer function for the source color space. The *inverse* of this
- `dst_transfer_function: ExternalTextureTransferFunction` - Transfer function for the destination color space. This will be applied
- `sample_transform: [f32; 6]` - Transform to apply to [`ImageSample`] coordinates.
- `load_transform: [f32; 6]` - Transform to apply to [`ImageLoad`] coordinates.

**Methods:**

- `fn map_label<'a, K, impl FnOnce(&'a L) -> K>(self: &'a Self, fun: impl Trait) -> ExternalTextureDescriptor<K>` - Takes a closure and maps the label of the external texture descriptor into another.
- `fn num_planes(self: &Self) -> usize` - The number of underlying planes used by the external texture.

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::texture::external_texture::ExternalTextureFormat

*Enum*

Format of an `ExternalTexture`. This indicates the number of underlying
planes used by the `ExternalTexture` as well as each plane's format.

**Variants:**
- `Rgba` - Single [`TextureFormat::Rgba8Unorm`] or [`TextureFormat::Bgra8Unorm`] format plane.
- `Nv12` - [`TextureFormat::R8Unorm`] Y plane, and [`TextureFormat::Rg8Unorm`]
- `Yu12` - Separate [`TextureFormat::R8Unorm`] Y, Cb, and Cr planes.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::texture::external_texture::ExternalTextureTransferFunction

*Struct*

Parameters describing a gamma encoding transfer function in the form
tf = { k * linear                   | linear < b
     { a * pow(linear, 1/g) - (a-1) | linear >= b

**Fields:**
- `a: f32`
- `b: f32`
- `g: f32`
- `k: f32`

**Traits:** Copy, Zeroable, Pod

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Default**
  - `fn default() -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



