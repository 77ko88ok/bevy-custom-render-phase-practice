**wgpu_core > command > transfer**

# Module: command::transfer

## Contents

**Enums**

- [`CopySide`](#copyside)
- [`TransferError`](#transfererror) - Error encountered while attempting a data transfer.

---

## wgpu_core::command::transfer::CopySide

*Enum*

**Variants:**
- `Source`
- `Destination`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_core::command::transfer::TransferError

*Enum*

Error encountered while attempting a data transfer.

**Variants:**
- `SameSourceDestinationBuffer`
- `MissingBufferUsage(crate::MissingBufferUsageError)`
- `MissingTextureUsage(crate::MissingTextureUsageError)`
- `BufferStartOffsetOverrun{ start_offset: wgt::BufferAddress, buffer_size: wgt::BufferAddress, side: CopySide }`
- `BufferEndOffsetOverrun{ start_offset: wgt::BufferAddress, size: wgt::BufferAddress, buffer_size: wgt::BufferAddress, side: CopySide }`
- `TextureOverrun{ start_offset: u32, end_offset: u32, texture_size: u32, dimension: crate::TextureErrorDimension, side: CopySide }`
- `UnsupportedPartialTransfer{ format: wgt::TextureFormat, sample_count: u32, start_offset: u32, end_offset: u32, texture_size: u32, dimension: crate::TextureErrorDimension, side: CopySide }`
- `InvalidCopyWithinSameTexture{ src_aspects: wgt::TextureAspect, dst_aspects: wgt::TextureAspect, src_origin_z: u32, dst_origin_z: u32, array_layer_count: u32 }`
- `InvalidTextureAspect{ format: wgt::TextureFormat, aspect: wgt::TextureAspect }`
- `InvalidTextureMipLevel{ level: u32, total: u32 }`
- `InvalidDimensionExternal`
- `UnalignedBufferOffset(wgt::BufferAddress)`
- `UnalignedCopySize(wgt::BufferAddress)`
- `UnalignedCopyWidth`
- `UnalignedCopyHeight`
- `UnalignedCopyOriginX`
- `UnalignedCopyOriginY`
- `UnalignedBytesPerRow`
- `UnspecifiedBytesPerRow`
- `UnspecifiedRowsPerImage`
- `InvalidBytesPerRow`
- `InvalidRowsPerImage`
- `SizeOverflow`
- `CopySrcMissingAspects`
- `CopyDstMissingAspects`
- `CopyAspectNotOne`
- `CopyFromForbiddenTextureFormat(wgt::TextureFormat)`
- `CopyFromForbiddenTextureFormatAspect{ format: wgt::TextureFormat, aspect: wgt::TextureAspect }`
- `CopyToForbiddenTextureFormat(wgt::TextureFormat)`
- `CopyToForbiddenTextureFormatAspect{ format: wgt::TextureFormat, aspect: wgt::TextureAspect }`
- `ExternalCopyToForbiddenTextureFormat(wgt::TextureFormat)`
- `TextureFormatsNotCopyCompatible{ src_format: wgt::TextureFormat, dst_format: wgt::TextureFormat }`
- `MemoryInitFailure(super::ClearError)`
- `MissingDownlevelFlags(crate::device::MissingDownlevelFlags)`
- `InvalidSampleCount{ sample_count: u32 }`
- `SampleCountNotEqual{ src_sample_count: u32, dst_sample_count: u32 }`
- `InvalidMipLevel{ requested: u32, count: u32 }`
- `BufferNotAvailable`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: MissingBufferUsageError) -> Self`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **From**
  - `fn from(value: BufferTextureCopyInfoError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: MissingDownlevelFlags) -> Self`
- **From**
  - `fn from(source: ClearError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: MissingTextureUsageError) -> Self`



