**wgpu_types > origin_extent**

# Module: origin_extent

## Contents

**Structs**

- [`Extent3d`](#extent3d) - Extent of a texture related operation.
- [`Origin2d`](#origin2d) - Origin of a copy from a 2D image.
- [`Origin3d`](#origin3d) - Origin of a copy to/from a texture.

---

## wgpu_types::origin_extent::Extent3d

*Struct*

Extent of a texture related operation.

Corresponds to [WebGPU `GPUExtent3D`](
https://gpuweb.github.io/gpuweb/#dictdef-gpuextent3ddict).

**Fields:**
- `width: u32` - Width of the extent
- `height: u32` - Height of the extent
- `depth_or_array_layers: u32` - The depth of the extent or the number of array layers

**Methods:**

- `fn physical_size(self: &Self, format: crate::TextureFormat) -> Self` - Calculates the [physical size] backing a texture of the given
- `fn max_mips(self: &Self, dim: TextureDimension) -> u32` - Calculates the maximum possible count of mipmaps.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## wgpu_types::origin_extent::Origin2d

*Struct*

Origin of a copy from a 2D image.

Corresponds to [WebGPU `GPUOrigin2D`](
https://gpuweb.github.io/gpuweb/#dictdef-gpuorigin2ddict).

**Fields:**
- `x: u32`
- `y: u32`

**Methods:**

- `fn to_3d(self: Self, z: u32) -> Origin3d` - Adds the third dimension to this origin

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## wgpu_types::origin_extent::Origin3d

*Struct*

Origin of a copy to/from a texture.

Corresponds to [WebGPU `GPUOrigin3D`](
https://gpuweb.github.io/gpuweb/#dictdef-gpuorigin3ddict).

**Fields:**
- `x: u32` - X position of the origin
- `y: u32` - Y position of the origin
- `z: u32` - Z position of the origin

**Methods:**

- `fn to_2d(self: Self) -> Origin2d` - Removes the third dimension from this origin

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



