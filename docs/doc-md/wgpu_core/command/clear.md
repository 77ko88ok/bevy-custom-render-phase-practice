**wgpu_core > command > clear**

# Module: command::clear

## Contents

**Enums**

- [`ClearError`](#clearerror) - Error encountered while attempting a clear.

---

## wgpu_core::command::clear::ClearError

*Enum*

Error encountered while attempting a clear.

**Variants:**
- `DestroyedResource(crate::DestroyedResourceError)`
- `MissingFeatures(crate::MissingFeatures)`
- `NoValidTextureClearMode(crate::ResourceErrorIdent)`
- `UnalignedFillSize(wgt::BufferAddress)`
- `UnalignedBufferOffset(wgt::BufferAddress)`
- `OffsetPlusSizeExceeds64BitBounds{ start_offset: wgt::BufferAddress, requested_size: wgt::BufferAddress }`
- `BufferOverrun{ start_offset: wgt::BufferAddress, end_offset: wgt::BufferAddress, buffer_size: wgt::BufferAddress }`
- `MissingBufferUsage(crate::MissingBufferUsageError)`
- `MissingTextureAspect{ texture_format: wgt::TextureFormat, subresource_range_aspects: wgt::TextureAspect }`
- `InvalidTextureLevelRange{ texture_level_range: core::ops::Range<u32>, subresource_base_mip_level: u32, subresource_mip_level_count: Option<u32> }`
- `InvalidTextureLayerRange{ texture_layer_range: core::ops::Range<u32>, subresource_base_array_layer: u32, subresource_array_layer_count: Option<u32> }`
- `Device(crate::DeviceError)`
- `EncoderState(crate::EncoderStateError)`
- `InvalidResource(crate::InvalidResourceError)`

**Trait Implementations:**

- **From**
  - `fn from(source: DeviceError) -> Self`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: MissingBufferUsageError) -> Self`
- **From**
  - `fn from(source: InvalidResourceError) -> Self`
- **From**
  - `fn from(value: InvalidOrDestroyedResourceError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: MissingFeatures) -> Self`
- **From**
  - `fn from(source: EncoderStateError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: DestroyedResourceError) -> Self`



