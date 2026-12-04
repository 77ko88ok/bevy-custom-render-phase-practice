**wgpu_types > texture > external_image**

# Module: texture::external_image

## Contents

**Structs**

- [`CopyExternalImageDestInfo`](#copyexternalimagedestinfo) - View of a texture which can be used to copy to a texture, including

**Enums**

- [`PredefinedColorSpace`](#predefinedcolorspace) - Color spaces supported on the web.

---

## wgpu_types::texture::external_image::CopyExternalImageDestInfo

*Struct*

View of a texture which can be used to copy to a texture, including
color space and alpha premultiplication information.

Corresponds to [WebGPU `GPUCopyExternalImageDestInfo`](
https://gpuweb.github.io/gpuweb/#dictdef-gpuimagecopytexturetagged).

**Generic Parameters:**
- T

**Fields:**
- `texture: T` - The texture to be copied to/from.
- `mip_level: u32` - The target mip level of the texture.
- `origin: crate::Origin3d` - The base texel of the texture in the selected `mip_level`.
- `aspect: crate::TextureAspect` - The copy aspect.
- `color_space: PredefinedColorSpace` - The color space of this texture.
- `premultiplied_alpha: bool` - The premultiplication of this texture

**Methods:**

- `fn to_untagged(self: Self) -> crate::TexelCopyTextureInfo<T>` - Removes the colorspace information from the type.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



## wgpu_types::texture::external_image::PredefinedColorSpace

*Enum*

Color spaces supported on the web.

Corresponds to [HTML Canvas `PredefinedColorSpace`](
https://html.spec.whatwg.org/multipage/canvas.html#predefinedcolorspace).

**Variants:**
- `Srgb` - sRGB color space
- `DisplayP3` - Display-P3 color space

**Traits:** Copy, Eq

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



