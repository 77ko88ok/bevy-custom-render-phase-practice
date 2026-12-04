**wgpu_core > resource**

# Module: resource

## Contents

**Structs**

- [`Blas`](#blas)
- [`Buffer`](#buffer)
- [`BufferMapOperation`](#buffermapoperation)
- [`DestroyedBuffer`](#destroyedbuffer) - A buffer that has been marked as destroyed and is staged for actual deletion soon.
- [`DestroyedQuerySet`](#destroyedqueryset) - A query set that has been marked as destroyed and is staged for actual deletion soon
- [`DestroyedResourceError`](#destroyedresourceerror)
- [`DestroyedTexture`](#destroyedtexture) - A texture that has been marked as destroyed and is staged for actual deletion soon.
- [`ExternalTexture`](#externaltexture)
- [`FlushedStagingBuffer`](#flushedstagingbuffer)
- [`InvalidResourceError`](#invalidresourceerror)
- [`MissingBufferUsageError`](#missingbufferusageerror)
- [`MissingTextureUsageError`](#missingtextureusageerror)
- [`QuerySet`](#queryset)
- [`ResourceErrorIdent`](#resourceerrorident)
- [`Sampler`](#sampler)
- [`SamplerDescriptor`](#samplerdescriptor) - Describes a [`Sampler`]
- [`StagingBuffer`](#stagingbuffer) - A temporary buffer, consumed by the command that uses it.
- [`Texture`](#texture)
- [`TextureView`](#textureview)
- [`TextureViewDescriptor`](#textureviewdescriptor) - Describes a [`TextureView`].
- [`Tlas`](#tlas)

**Enums**

- [`BufferAccessError`](#bufferaccesserror)
- [`CreateBufferError`](#createbuffererror)
- [`CreateExternalTextureError`](#createexternaltextureerror)
- [`CreateQuerySetError`](#createqueryseterror)
- [`CreateSamplerError`](#createsamplererror)
- [`CreateTextureError`](#createtextureerror)
- [`CreateTextureViewError`](#createtextureviewerror)
- [`DestructibleResourceState`](#destructibleresourcestate)
- [`Fallible`](#fallible)
- [`InvalidOrDestroyedResourceError`](#invalidordestroyedresourceerror)
- [`ResourceState`](#resourcestate)
- [`SamplerFilterErrorType`](#samplerfiltererrortype)
- [`TextureClearMode`](#textureclearmode)
- [`TextureDimensionError`](#texturedimensionerror)
- [`TextureErrorDimension`](#textureerrordimension)
- [`TextureViewNotRenderableReason`](#textureviewnotrenderablereason)

**Traits**

- [`Labeled`](#labeled)
- [`ParentDevice`](#parentdevice)
- [`RawResourceAccess`](#rawresourceaccess) - Allow access to the hal resource as guarded by the `SnatchGuard`.
- [`ResourceType`](#resourcetype)

**Type Aliases**

- [`BlasCompactCallback`](#blascompactcallback)
- [`BlasDescriptor`](#blasdescriptor)
- [`BlasPrepareCompactResult`](#blaspreparecompactresult)
- [`BufferAccessResult`](#bufferaccessresult)
- [`BufferDescriptor`](#bufferdescriptor)
- [`BufferMapCallback`](#buffermapcallback)
- [`ExternalTextureDescriptor`](#externaltexturedescriptor)
- [`QuerySetDescriptor`](#querysetdescriptor)
- [`TextureDescriptor`](#texturedescriptor)
- [`TlasDescriptor`](#tlasdescriptor)

---

## wgpu_core::resource::Blas

*Struct*

**Traits:** ResourceType

**Trait Implementations:**

- **ParentDevice**
  - `fn device(self: &Self) -> &Arc<Device>`
- **RawResourceAccess**
  - `fn raw<'a>(self: &'a Self, guard: &'a SnatchGuard) -> Option<&'a <Self as >::DynResource>`
- **Drop**
  - `fn drop(self: & mut Self)`
- **Labeled**
  - `fn label(self: &Self) -> &str`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::resource::BlasCompactCallback

*Type Alias*: `alloc::boxed::Box<dyn FnOnce>`



## wgpu_core::resource::BlasDescriptor

*Type Alias*: `wgt::CreateBlasDescriptor<crate::Label<'a>>`



## wgpu_core::resource::BlasPrepareCompactResult

*Type Alias*: `Result<(), crate::BlasPrepareCompactError>`



## wgpu_core::resource::Buffer

*Struct*

**Methods:**

- `fn resolve_binding_size(self: &Self, offset: wgt::BufferAddress, binding_size: Option<wgt::BufferSize>) -> Result<u64, BindingError>` - Resolve the size of a binding for buffer with `offset` and `size`.
- `fn binding<'a>(self: &'a Self, offset: wgt::BufferAddress, binding_size: Option<wgt::BufferSize>, snatch_guard: &'a SnatchGuard) -> Result<(hal::BufferBinding<'a, dyn hal::DynBuffer>, u64), BindingError>` - Create a new [`hal::BufferBinding`] for the buffer with `offset` and
- `fn map_async(self: &Arc<Self>, offset: wgt::BufferAddress, size: Option<wgt::BufferAddress>, op: BufferMapOperation) -> Result<SubmissionIndex, BufferAccessError>` - Schedule buffer mapping.
- `fn get_mapped_range(self: &Arc<Self>, offset: wgt::BufferAddress, size: Option<wgt::BufferAddress>) -> Result<(NonNull<u8>, u64), BufferAccessError>`
- `fn unmap(self: &Arc<Self>) -> Result<(), BufferAccessError>`
- `fn destroy(self: &Arc<Self>)`

**Traits:** ResourceType

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Labeled**
  - `fn label(self: &Self) -> &str`
- **RawResourceAccess**
  - `fn raw<'a>(self: &'a Self, guard: &'a SnatchGuard) -> Option<&'a <Self as >::DynResource>`
- **ParentDevice**
  - `fn device(self: &Self) -> &Arc<Device>`



## wgpu_core::resource::BufferAccessError

*Enum*

**Variants:**
- `Device(crate::DeviceError)`
- `Failed`
- `DestroyedResource(DestroyedResourceError)`
- `AlreadyMapped`
- `MapAlreadyPending`
- `MissingBufferUsage(MissingBufferUsageError)`
- `NotMapped`
- `UnalignedRange`
- `UnalignedOffset{ offset: wgt::BufferAddress }`
- `UnalignedRangeSize{ range_size: wgt::BufferAddress }`
- `OutOfBoundsStartOffsetUnderrun{ index: wgt::BufferAddress, min: wgt::BufferAddress }`
- `OutOfBoundsStartOffsetOverrun{ index: wgt::BufferAddress, max: wgt::BufferAddress }`
- `OutOfBoundsEndOffsetOverrun{ index: wgt::BufferAddress, size: wgt::BufferAddress, max: wgt::BufferAddress }`
- `MapAborted`
- `InvalidResource(InvalidResourceError)`
- `MapStartOffsetOverrun{ offset: wgt::BufferAddress, buffer_size: wgt::BufferAddress }`
- `MapEndOffsetOverrun{ offset: wgt::BufferAddress, size: wgt::BufferAddress, buffer_size: wgt::BufferAddress }`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: InvalidResourceError) -> Self`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: MissingBufferUsageError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: DestroyedResourceError) -> Self`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`



## wgpu_core::resource::BufferAccessResult

*Type Alias*: `Result<(), BufferAccessError>`



## wgpu_core::resource::BufferDescriptor

*Type Alias*: `wgt::BufferDescriptor<crate::Label<'a>>`



## wgpu_core::resource::BufferMapCallback

*Type Alias*: `alloc::boxed::Box<dyn FnOnce>`



## wgpu_core::resource::BufferMapOperation

*Struct*

**Fields:**
- `host: crate::HostMap`
- `callback: Option<BufferMapCallback>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## wgpu_core::resource::CreateBufferError

*Enum*

**Variants:**
- `Device(crate::DeviceError)`
- `AccessError(BufferAccessError)`
- `UnalignedSize`
- `InvalidUsage(wgt::BufferUsages)`
- `UsageMismatch(wgt::BufferUsages)`
- `MaxBufferSize{ requested: u64, maximum: u64 }`
- `MissingDownlevelFlags(crate::MissingDownlevelFlags)`
- `MissingFeatures(crate::MissingFeatures)`
- `IndirectValidationBindGroup(crate::DeviceError)`

**Trait Implementations:**

- **From**
  - `fn from(source: DeviceError) -> Self`
- **From**
  - `fn from(source: MissingDownlevelFlags) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: MissingFeatures) -> Self`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: BufferAccessError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`



## wgpu_core::resource::CreateExternalTextureError

*Enum*

**Variants:**
- `Device(crate::DeviceError)`
- `MissingFeatures(crate::MissingFeatures)`
- `InvalidResource(InvalidResourceError)`
- `CreateBuffer(CreateBufferError)`
- `QueueWrite(queue::QueueWriteError)`
- `IncorrectPlaneCount{ format: wgt::ExternalTextureFormat, expected: usize, provided: usize }`
- `InvalidPlaneMultisample(u32)`
- `InvalidPlaneSampleType{ format: wgt::TextureFormat, sample_type: wgt::TextureSampleType }`
- `InvalidPlaneDimension(wgt::TextureViewDimension)`
- `MissingTextureUsage(MissingTextureUsageError)`
- `InvalidPlaneFormat{ format: wgt::ExternalTextureFormat, plane: usize, expected: u8, provided: wgt::TextureFormat }`

**Trait Implementations:**

- **From**
  - `fn from(source: DeviceError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **From**
  - `fn from(source: MissingFeatures) -> Self`
- **From**
  - `fn from(source: MissingTextureUsageError) -> Self`
- **From**
  - `fn from(source: InvalidResourceError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: CreateBufferError) -> Self`
- **From**
  - `fn from(source: queue::QueueWriteError) -> Self`



## wgpu_core::resource::CreateQuerySetError

*Enum*

**Variants:**
- `Device(crate::DeviceError)`
- `ZeroCount`
- `TooManyQueries{ count: u32, maximum: u32 }`
- `MissingFeatures(crate::MissingFeatures)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: MissingFeatures) -> Self`



## wgpu_core::resource::CreateSamplerError

*Enum*

**Variants:**
- `Device(crate::DeviceError)`
- `InvalidLodMinClamp(f32)`
- `InvalidLodMaxClamp{ lod_min_clamp: f32, lod_max_clamp: f32 }`
- `InvalidAnisotropy(u16)`
- `InvalidFilterModeWithAnisotropy{ filter_type: SamplerFilterErrorType, filter_mode: wgt::FilterMode, anisotropic_clamp: u16 }`
- `InvalidMipmapFilterModeWithAnisotropy{ filter_type: SamplerFilterErrorType, filter_mode: wgt::MipmapFilterMode, anisotropic_clamp: u16 }`
- `MissingFeatures(crate::MissingFeatures)`

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: MissingFeatures) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: DeviceError) -> Self`



## wgpu_core::resource::CreateTextureError

*Enum*

**Variants:**
- `Device(crate::DeviceError)`
- `CreateTextureView(CreateTextureViewError)`
- `InvalidUsage(wgt::TextureUsages)`
- `InvalidDimension(TextureDimensionError)`
- `InvalidDepthDimension(wgt::TextureDimension, wgt::TextureFormat)`
- `InvalidCompressedDimension(wgt::TextureDimension, wgt::TextureFormat)`
- `InvalidMipLevelCount{ requested: u32, maximum: u32 }`
- `InvalidFormatUsages(wgt::TextureUsages, wgt::TextureFormat, bool)`
- `InvalidViewFormat(wgt::TextureFormat, wgt::TextureFormat)`
- `InvalidTransientTextureUsage(wgt::TextureUsages)`
- `InvalidTransientTextureViewFormats`
- `InvalidDimensionUsages(wgt::TextureUsages, wgt::TextureDimension)`
- `InvalidMultisampledStorageBinding`
- `InvalidMultisampledFormat(wgt::TextureFormat)`
- `InvalidSampleCount(u32, wgt::TextureFormat, alloc::vec::Vec<u32>, alloc::vec::Vec<u32>)`
- `MultisampledNotRenderAttachment`
- `InvalidTransientTextureMipLevelCount(u32)`
- `InvalidTransientTextureLayerCount(u32)`
- `MissingFeatures(wgt::TextureFormat, crate::MissingFeatures)`
- `MissingDownlevelFlags(crate::MissingDownlevelFlags)`

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **From**
  - `fn from(source: TextureDimensionError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: CreateTextureViewError) -> Self`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(source: MissingDownlevelFlags) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## wgpu_core::resource::CreateTextureViewError

*Enum*

**Variants:**
- `Device(crate::DeviceError)`
- `DestroyedResource(DestroyedResourceError)`
- `InvalidTextureViewDimension{ view: wgt::TextureViewDimension, texture: wgt::TextureDimension }`
- `TextureViewFormatNotRenderable(wgt::TextureFormat)`
- `TextureViewFormatNotStorage(wgt::TextureFormat)`
- `InvalidTextureViewUsage{ view: wgt::TextureUsages, texture: wgt::TextureUsages }`
- `InvalidMultisampledTextureViewDimension(wgt::TextureViewDimension)`
- `InvalidCubemapTextureDepth{ depth: u32 }`
- `InvalidCubemapArrayTextureDepth{ depth: u32 }`
- `InvalidCubeTextureViewSize`
- `ZeroMipLevelCount`
- `ZeroArrayLayerCount`
- `TooManyMipLevels{ base_mip_level: u32, mip_level_count: u32, total: u32 }`
- `TooManyArrayLayers{ base_array_layer: u32, array_layer_count: u32, total: u32 }`
- `InvalidArrayLayerCount{ requested: u32, dim: wgt::TextureViewDimension }`
- `InvalidAspect{ texture_format: wgt::TextureFormat, requested_aspect: wgt::TextureAspect }`
- `FormatReinterpretation{ texture: wgt::TextureFormat, view: wgt::TextureFormat }`
- `InvalidTransientTextureViewUsage{ texture: wgt::TextureUsages, view: wgt::TextureUsages }`
- `InvalidResource(InvalidResourceError)`
- `MissingFeatures(crate::MissingFeatures)`

**Trait Implementations:**

- **From**
  - `fn from(source: InvalidResourceError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **From**
  - `fn from(source: DestroyedResourceError) -> Self`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(value: InvalidOrDestroyedResourceError) -> Self`
- **From**
  - `fn from(source: MissingFeatures) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`



## wgpu_core::resource::DestroyedBuffer

*Struct*

A buffer that has been marked as destroyed and is staged for actual deletion soon.

**Methods:**

- `fn label(self: &Self) -> &dyn fmt::Debug`

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::resource::DestroyedQuerySet

*Struct*

A query set that has been marked as destroyed and is staged for actual deletion soon

**Methods:**

- `fn label(self: &Self) -> &dyn fmt::Debug`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Drop**
  - `fn drop(self: & mut Self)`



## wgpu_core::resource::DestroyedResourceError

*Struct*

**Tuple Struct**: `(ResourceErrorIdent)`

**Traits:** Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## wgpu_core::resource::DestroyedTexture

*Struct*

A texture that has been marked as destroyed and is staged for actual deletion soon.

**Methods:**

- `fn label(self: &Self) -> &dyn fmt::Debug`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Drop**
  - `fn drop(self: & mut Self)`



## wgpu_core::resource::DestructibleResourceState

*Enum*

**Generic Parameters:**
- T

**Variants:**
- `Valid(T)`
- `Invalid`
- `Destroyed`

**Methods:**

- `fn as_ref(self: &Self) -> DestructibleResourceState<&T>`
- `fn take(self: & mut Self) -> DestructibleResourceState<T>`
- `fn maybe_valid(self: Self) -> Option<T>`



## wgpu_core::resource::ExternalTexture

*Struct*

**Methods:**

- `fn destroy(self: &Arc<Self>)`

**Traits:** ResourceType

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Labeled**
  - `fn label(self: &Self) -> &str`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ParentDevice**
  - `fn device(self: &Self) -> &Arc<Device>`



## wgpu_core::resource::ExternalTextureDescriptor

*Type Alias*: `wgt::ExternalTextureDescriptor<crate::Label<'a>>`



## wgpu_core::resource::Fallible

*Enum*

**Generic Parameters:**
- T

**Variants:**
- `Valid(alloc::sync::Arc<T>)`
- `Invalid(alloc::sync::Arc<alloc::string::String>)`

**Methods:**

- `fn get(self: Self) -> Result<Arc<T>, InvalidResourceError>`

**Traits:** ResourceType

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::resource::FlushedStagingBuffer

*Struct*

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::resource::InvalidOrDestroyedResourceError

*Enum*

**Variants:**
- `InvalidResource(InvalidResourceError)`
- `DestroyedResource(DestroyedResourceError)`

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: DestroyedResourceError) -> Self`
- **From**
  - `fn from(source: InvalidResourceError) -> Self`



## wgpu_core::resource::InvalidResourceError

*Struct*

**Tuple Struct**: `(ResourceErrorIdent)`

**Traits:** Error

**Trait Implementations:**

- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::resource::Labeled

*Trait*

**Methods:**

- `label`: Returns a string identifying this resource for logging and errors.
- `error_ident`



## wgpu_core::resource::MissingBufferUsageError

*Struct*

**Traits:** Error

**Trait Implementations:**

- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::resource::MissingTextureUsageError

*Struct*

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`



## wgpu_core::resource::ParentDevice

*Trait*

**Methods:**

- `device`
- `is_equal`
- `same_device_as`
- `same_device`



## wgpu_core::resource::QuerySet

*Struct*

**Methods:**

- `fn destroy(self: &Arc<Self>)`

**Traits:** ResourceType

**Trait Implementations:**

- **Labeled**
  - `fn label(self: &Self) -> &str`
- **Drop**
  - `fn drop(self: & mut Self)`
- **ParentDevice**
  - `fn device(self: &Self) -> &Arc<Device>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **RawResourceAccess**
  - `fn raw<'a>(self: &'a Self, guard: &'a SnatchGuard) -> Option<&'a <Self as >::DynResource>`



## wgpu_core::resource::QuerySetDescriptor

*Type Alias*: `wgt::QuerySetDescriptor<crate::Label<'a>>`



## wgpu_core::resource::RawResourceAccess

*Trait*

Allow access to the hal resource as guarded by the `SnatchGuard`.

**Methods:**

- `DynResource`
- `raw`: Get access to the raw resource if it is not destroyed.
- `try_raw`: Get access to the raw resource if it is not destroyed.



## wgpu_core::resource::ResourceErrorIdent

*Struct*

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> Result<(), fmt::Error>`



## wgpu_core::resource::ResourceState

*Enum*

**Generic Parameters:**
- T

**Variants:**
- `Valid(T)`
- `Invalid`

**Methods:**

- `fn as_ref(self: &Self) -> ResourceState<&T>`
- `fn valid(self: Self) -> Option<T>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::resource::ResourceType

*Trait*

**Methods:**

- `TYPE`



## wgpu_core::resource::Sampler

*Struct*

**Traits:** ResourceType

**Trait Implementations:**

- **Labeled**
  - `fn label(self: &Self) -> &str`
- **Drop**
  - `fn drop(self: & mut Self)`
- **ParentDevice**
  - `fn device(self: &Self) -> &Arc<Device>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::resource::SamplerDescriptor

*Struct*

Describes a [`Sampler`]

**Generic Parameters:**
- 'a

**Fields:**
- `label: crate::Label<'a>` - Debug label of the sampler.
- `address_modes: [wgt::AddressMode; 3]` - How to deal with out of bounds accesses in the u (i.e. x) direction
- `mag_filter: wgt::FilterMode` - How to filter the texture when it needs to be magnified (made larger)
- `min_filter: wgt::FilterMode` - How to filter the texture when it needs to be minified (made smaller)
- `mipmap_filter: wgt::MipmapFilterMode` - How to filter between mip map levels
- `lod_min_clamp: f32` - Minimum level of detail (i.e. mip level) to use
- `lod_max_clamp: f32` - Maximum level of detail (i.e. mip level) to use
- `compare: Option<wgt::CompareFunction>` - If this is enabled, this is a comparison sampler using the given comparison function.
- `anisotropy_clamp: u16` - Must be at least 1. If this is not 1, all filter modes must be linear.
- `border_color: Option<wgt::SamplerBorderColor>` - Border color to use when address_mode is

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::resource::SamplerFilterErrorType

*Enum*

**Variants:**
- `MagFilter`
- `MinFilter`
- `MipmapFilter`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## wgpu_core::resource::StagingBuffer

*Struct*

A temporary buffer, consumed by the command that uses it.

A [`StagingBuffer`] is designed for one-shot uploads of data to the GPU. It
is always created mapped, and the command that uses it destroys the buffer
when it is done.

[`StagingBuffer`]s can be created with [`queue_create_staging_buffer`] and
used with [`queue_write_staging_buffer`]. They are also used internally by
operations like [`queue_write_texture`] that need to upload data to the GPU,
but that don't belong to any particular wgpu command buffer.

Used `StagingBuffer`s are accumulated in [`Device::pending_writes`], to be
freed once their associated operation's queue submission has finished
execution.

[`queue_create_staging_buffer`]: crate::global::Global::queue_create_staging_buffer
[`queue_write_staging_buffer`]: crate::global::Global::queue_write_staging_buffer
[`queue_write_texture`]: crate::global::Global::queue_write_texture
[`Device::pending_writes`]: crate::device::Device

**Traits:** Send, ResourceType, Sync

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::resource::Texture

*Struct*

**Methods:**

- `fn destroy(self: &Arc<Self>)`

**Traits:** ResourceType

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Borrow**
  - `fn borrow(self: &Self) -> &TextureSelector`
- **Labeled**
  - `fn label(self: &Self) -> &str`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ParentDevice**
  - `fn device(self: &Self) -> &Arc<Device>`
- **RawResourceAccess**
  - `fn raw<'a>(self: &'a Self, guard: &'a SnatchGuard) -> Option<&'a <Self as >::DynResource>`



## wgpu_core::resource::TextureClearMode

*Enum*

**Variants:**
- `BufferCopy`
- `RenderPass{ clear_views: smallvec::SmallVec<[core::ManuallyDrop<alloc::boxed::Box<dyn hal::DynTextureView>>; 1]>, is_color: bool }`
- `Surface{ clear_view: core::ManuallyDrop<alloc::boxed::Box<dyn hal::DynTextureView>> }`
- `None`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::resource::TextureDescriptor

*Type Alias*: `wgt::TextureDescriptor<crate::Label<'a>, alloc::vec::Vec<wgt::TextureFormat>>`



## wgpu_core::resource::TextureDimensionError

*Enum*

**Variants:**
- `Zero(TextureErrorDimension)`
- `LimitExceeded{ dim: TextureErrorDimension, given: u32, limit: u32 }`
- `InvalidSampleCount(u32)`
- `NotMultipleOfBlockWidth{ width: u32, block_width: u32, format: wgt::TextureFormat }`
- `NotMultipleOfBlockHeight{ height: u32, block_height: u32, format: wgt::TextureFormat }`
- `WidthNotMultipleOf{ width: u32, multiple: u32, format: wgt::TextureFormat }`
- `HeightNotMultipleOf{ height: u32, multiple: u32, format: wgt::TextureFormat }`
- `MultisampledDepthOrArrayLayer(u32)`

**Traits:** Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## wgpu_core::resource::TextureErrorDimension

*Enum*

**Variants:**
- `X`
- `Y`
- `Z`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::resource::TextureView

*Struct*

**Traits:** ResourceType

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **ParentDevice**
  - `fn device(self: &Self) -> &Arc<Device>`
- **RawResourceAccess**
  - `fn raw<'a>(self: &'a Self, guard: &'a SnatchGuard) -> Option<&'a <Self as >::DynResource>`
  - `fn try_raw<'a>(self: &'a Self, guard: &'a SnatchGuard) -> Result<&'a <Self as >::DynResource, DestroyedResourceError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Labeled**
  - `fn label(self: &Self) -> &str`



## wgpu_core::resource::TextureViewDescriptor

*Struct*

Describes a [`TextureView`].

**Generic Parameters:**
- 'a

**Fields:**
- `label: crate::Label<'a>` - Debug label of the texture view.
- `format: Option<wgt::TextureFormat>` - Format of the texture view, or `None` for the same format as the texture
- `dimension: Option<wgt::TextureViewDimension>` - The dimension of the texture view.
- `usage: Option<wgt::TextureUsages>` - The allowed usage(s) for the texture view. Must be a subset of the usage flags of the texture.
- `range: wgt::ImageSubresourceRange` - Range within the texture that is accessible via this view.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## wgpu_core::resource::TextureViewNotRenderableReason

*Enum*

**Variants:**
- `Usage(wgt::TextureUsages)`
- `Dimension(wgt::TextureViewDimension)`
- `MipLevelCount(u32)`
- `ArrayLayerCount(u32)`
- `Aspects(hal::FormatAspects)`

**Traits:** Copy, Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## wgpu_core::resource::Tlas

*Struct*

**Traits:** ResourceType

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **RawResourceAccess**
  - `fn raw<'a>(self: &'a Self, guard: &'a SnatchGuard) -> Option<&'a <Self as >::DynResource>`
- **Labeled**
  - `fn label(self: &Self) -> &str`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ParentDevice**
  - `fn device(self: &Self) -> &Arc<Device>`



## wgpu_core::resource::TlasDescriptor

*Type Alias*: `wgt::CreateTlasDescriptor<crate::Label<'a>>`



