**wgpu_core > binding_model**

# Module: binding_model

## Contents

**Structs**

- [`BindGroup`](#bindgroup)
- [`BindGroupDescriptor`](#bindgroupdescriptor) - Describes a group of bindings and the resources to be bound.
- [`BindGroupDynamicBindingData`](#bindgroupdynamicbindingdata)
- [`BindGroupEntry`](#bindgroupentry) - Bindable resource and the slot to bind it to.
- [`BindGroupLayout`](#bindgrouplayout) - Bind group layout.
- [`BindGroupLayoutDescriptor`](#bindgrouplayoutdescriptor) - Describes a [`BindGroupLayout`].
- [`BindingTypeMaxCountError`](#bindingtypemaxcounterror)
- [`BufferBinding`](#bufferbinding)
- [`LateMinBufferBindingSizeMismatch`](#lateminbufferbindingsizemismatch)
- [`PipelineLayout`](#pipelinelayout)
- [`PipelineLayoutDescriptor`](#pipelinelayoutdescriptor) - Describes a pipeline layout.

**Enums**

- [`BindError`](#binderror)
- [`BindGroupLayoutEntryError`](#bindgrouplayoutentryerror)
- [`BindingError`](#bindingerror)
- [`BindingResource`](#bindingresource)
- [`BindingTypeMaxCountErrorKind`](#bindingtypemaxcounterrorkind)
- [`BindingZone`](#bindingzone)
- [`CreateBindGroupError`](#createbindgrouperror)
- [`CreateBindGroupLayoutError`](#createbindgrouplayouterror)
- [`CreatePipelineLayoutError`](#createpipelinelayouterror)
- [`GetBindGroupLayoutError`](#getbindgrouplayouterror)
- [`ImmediateUploadError`](#immediateuploaderror)
- [`RawBindGroupLayout`](#rawbindgrouplayout)

**Type Aliases**

- [`ResolvedBindGroupDescriptor`](#resolvedbindgroupdescriptor) - cbindgen:ignore
- [`ResolvedBindGroupEntry`](#resolvedbindgroupentry) - cbindgen:ignore
- [`ResolvedBindingResource`](#resolvedbindingresource)
- [`ResolvedBufferBinding`](#resolvedbufferbinding)
- [`ResolvedPipelineLayoutDescriptor`](#resolvedpipelinelayoutdescriptor) - cbindgen:ignore

---

## wgpu_core::binding_model::BindError

*Enum*

**Variants:**
- `DynamicOffsetCountNotZero{ group: u32, actual: usize }`
- `MismatchedDynamicOffsetCount{ bind_group: crate::ResourceErrorIdent, group: u32, actual: usize, expected: usize }`
- `UnalignedDynamicBinding{ bind_group: crate::ResourceErrorIdent, idx: usize, group: u32, binding: u32, offset: u32, alignment: u32, limit_name: &'static str }`
- `DynamicBindingOutOfBounds{ bind_group: crate::ResourceErrorIdent, idx: usize, group: u32, binding: u32, offset: u32, buffer_size: wgt::BufferAddress, binding_range: core::ops::Range<wgt::BufferAddress>, maximum_dynamic_offset: wgt::BufferAddress }`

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



## wgpu_core::binding_model::BindGroup

*Struct*

**Traits:** ResourceType

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **ParentDevice**
  - `fn device(self: &Self) -> &Arc<Device>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Labeled**
  - `fn label(self: &Self) -> &str`



## wgpu_core::binding_model::BindGroupDescriptor

*Struct*

Describes a group of bindings and the resources to be bound.

**Generic Parameters:**
- 'a
- BGL
- B
- S
- TV
- TLAS
- ET

**Fields:**
- `label: crate::Label<'a>` - Debug label of the bind group.
- `layout: BGL` - The [`BindGroupLayout`] that corresponds to this bind group.
- `entries: alloc::Cow<'a, [BindGroupEntry<'a, B, S, TV, TLAS, ET>]>` - The resources to bind to this bind group.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::binding_model::BindGroupDynamicBindingData

*Struct*

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::binding_model::BindGroupEntry

*Struct*

Bindable resource and the slot to bind it to.
cbindgen:ignore

**Generic Parameters:**
- 'a
- B
- S
- TV
- TLAS
- ET

**Fields:**
- `binding: u32` - Slot for which binding provides resource. Corresponds to an entry of the same
- `resource: BindingResource<'a, B, S, TV, TLAS, ET>` - Resource to attach to the binding

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::binding_model::BindGroupLayout

*Struct*

Bind group layout.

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



## wgpu_core::binding_model::BindGroupLayoutDescriptor

*Struct*

Describes a [`BindGroupLayout`].

**Generic Parameters:**
- 'a

**Fields:**
- `label: crate::Label<'a>` - Debug label of the bind group layout.
- `entries: alloc::Cow<'a, [wgt::BindGroupLayoutEntry]>` - Array of entries in this BindGroupLayout

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::binding_model::BindGroupLayoutEntryError

*Enum*

**Variants:**
- `StorageTextureCube`
- `StorageTextureAtomic`
- `ArrayUnsupported`
- `SampleTypeFloatFilterableBindingMultisampled`
- `Non2DMultisampled(wgt::TextureViewDimension)`
- `MissingFeatures(crate::MissingFeatures)`
- `MissingDownlevelFlags(crate::MissingDownlevelFlags)`

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: MissingDownlevelFlags) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: MissingFeatures) -> Self`



## wgpu_core::binding_model::BindingError

*Enum*

**Variants:**
- `DestroyedResource(crate::DestroyedResourceError)`
- `BindingRangeTooLarge{ buffer: crate::ResourceErrorIdent, offset: wgt::BufferAddress, binding_size: u64, buffer_size: u64 }`
- `BindingOffsetTooLarge{ buffer: crate::ResourceErrorIdent, offset: wgt::BufferAddress, buffer_size: u64 }`
- `UnbindingVertexBufferOffsetNotZero{ slot: u32, offset: u64 }`
- `UnbindingVertexBufferSizeNotZero{ slot: u32, size: u64 }`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: DestroyedResourceError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`



## wgpu_core::binding_model::BindingResource

*Enum*

**Generic Parameters:**
- 'a
- B
- S
- TV
- TLAS
- ET

**Variants:**
- `Buffer(BufferBinding<B>)`
- `BufferArray(alloc::Cow<'a, [BufferBinding<B>]>)`
- `Sampler(S)`
- `SamplerArray(alloc::Cow<'a, [S]>)`
- `TextureView(TV)`
- `TextureViewArray(alloc::Cow<'a, [TV]>)`
- `AccelerationStructure(TLAS)`
- `AccelerationStructureArray(alloc::Cow<'a, [TLAS]>)`
- `ExternalTexture(ET)`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::binding_model::BindingTypeMaxCountError

*Struct*

**Fields:**
- `kind: BindingTypeMaxCountErrorKind`
- `zone: BindingZone`
- `limit: u32`
- `count: u32`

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



## wgpu_core::binding_model::BindingTypeMaxCountErrorKind

*Enum*

**Variants:**
- `DynamicUniformBuffers`
- `DynamicStorageBuffers`
- `SampledTextures`
- `Samplers`
- `StorageBuffers`
- `StorageTextures`
- `UniformBuffers`
- `BindingArrayElements`
- `BindingArraySamplerElements`
- `BindingArrayAccelerationStructureElements`
- `AccelerationStructures`
- `BuffersAndAccelerationStructures`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::binding_model::BindingZone

*Enum*

**Variants:**
- `Stage(wgt::ShaderStages)`
- `Pipeline`

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::binding_model::BufferBinding

*Struct*

**Generic Parameters:**
- B

**Fields:**
- `buffer: B`
- `offset: wgt::BufferAddress`
- `size: Option<wgt::BufferAddress>` - Size of the binding. If `None`, the binding spans from `offset` to the

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::binding_model::CreateBindGroupError

*Enum*

**Variants:**
- `Device(crate::DeviceError)`
- `DestroyedResource(crate::DestroyedResourceError)`
- `BindingError(BindingError)`
- `BindingArrayPartialLengthMismatch{ actual: usize, expected: usize }`
- `BindingArrayLengthMismatch{ actual: usize, expected: usize }`
- `BindingArrayZeroLength`
- `BindingSizeTooSmall{ buffer: crate::ResourceErrorIdent, actual: u64, min: u64 }`
- `BindingZeroSize(crate::ResourceErrorIdent)`
- `BindingsNumMismatch{ actual: usize, expected: usize }`
- `DuplicateBinding(u32)`
- `MissingBindingDeclaration(u32)`
- `MissingBufferUsage(crate::MissingBufferUsageError)`
- `MissingTextureUsage(crate::MissingTextureUsageError)`
- `SingleBindingExpected`
- `UnalignedEffectiveBufferBindingSizeForStorage{ alignment: u32, size: u64 }`
- `UnalignedBufferOffset(wgt::BufferAddress, &'static str, u32)`
- `BufferRangeTooLarge{ binding: u32, given: u64, limit: u64 }`
- `WrongBindingType{ binding: u32, actual: wgt::BindingType, expected: &'static str }`
- `InvalidTextureMultisample{ binding: u32, layout_multisampled: bool, view_samples: u32 }`
- `InvalidTextureSampleType{ binding: u32, layout_sample_type: wgt::TextureSampleType, view_format: wgt::TextureFormat, view_sample_type: wgt::TextureSampleType }`
- `InvalidTextureDimension{ binding: u32, layout_dimension: wgt::TextureViewDimension, view_dimension: wgt::TextureViewDimension }`
- `InvalidStorageTextureFormat{ binding: u32, layout_format: wgt::TextureFormat, view_format: wgt::TextureFormat }`
- `InvalidStorageTextureMipLevelCount{ binding: u32, mip_level_count: u32 }`
- `InvalidExternalTextureMipLevelCount{ binding: u32, mip_level_count: u32 }`
- `InvalidExternalTextureFormat{ binding: u32, format: wgt::TextureFormat }`
- `WrongSamplerComparison{ binding: u32, layout_cmp: bool, sampler_cmp: bool }`
- `WrongSamplerFiltering{ binding: u32, layout_flt: bool, sampler_flt: bool }`
- `MissingTLASVertexReturn{ binding: u32 }`
- `DepthStencilAspect`
- `ResourceUsageCompatibility(crate::ResourceUsageCompatibilityError)`
- `InvalidResource(crate::InvalidResourceError)`

**Trait Implementations:**

- **From**
  - `fn from(source: MissingBufferUsageError) -> Self`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: DestroyedResourceError) -> Self`
- **From**
  - `fn from(source: InvalidResourceError) -> Self`
- **From**
  - `fn from(source: BindingError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **From**
  - `fn from(source: MissingTextureUsageError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## wgpu_core::binding_model::CreateBindGroupLayoutError

*Enum*

**Variants:**
- `Device(crate::DeviceError)`
- `ConflictBinding(u32)`
- `Entry{ binding: u32, error: BindGroupLayoutEntryError }`
- `TooManyBindings(BindingTypeMaxCountError)`
- `ContainsBothBindingArrayAndDynamicOffsetArray`
- `ContainsBothBindingArrayAndUniformBuffer`
- `InvalidBindingIndex{ binding: u32, maximum: u32 }`
- `InvalidVisibility(wgt::ShaderStages)`
- `UnsupportedStorageTextureAccess{ binding: u32, access: wgt::StorageTextureAccess, format: wgt::TextureFormat }`

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## wgpu_core::binding_model::CreatePipelineLayoutError

*Enum*

**Variants:**
- `Device(crate::DeviceError)`
- `MisalignedImmediateSize{ size: u32 }`
- `MissingFeatures(crate::MissingFeatures)`
- `ImmediateRangeTooLarge{ size: u32, max: u32 }`
- `TooManyBindings(BindingTypeMaxCountError)`
- `TooManyGroups{ actual: usize, max: usize }`
- `InvalidResource(crate::InvalidResourceError)`
- `BglHasExclusivePipeline{ index: usize, pipeline: alloc::string::String }`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: InvalidResourceError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: MissingFeatures) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`



## wgpu_core::binding_model::GetBindGroupLayoutError

*Enum*

**Variants:**
- `IndexOutOfRange{ index: u32, max: u32 }`
- `InvalidResource(crate::InvalidResourceError)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: InvalidResourceError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`



## wgpu_core::binding_model::ImmediateUploadError

*Enum*

**Variants:**
- `ImmediateOutOfMemory`
- `StartOffsetOverrun{ start_offset: u32, immediate_size: u32 }`
- `StartOffsetUnaligned(u32)`
- `SizeUnaligned(u32)`
- `EndOffsetOverrun{ start_offset: u32, size: u32, immediate_size: u32 }`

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



## wgpu_core::binding_model::LateMinBufferBindingSizeMismatch

*Struct*

**Fields:**
- `group_index: u32`
- `binding_index: u32`
- `shader_size: wgt::BufferAddress`
- `bound_size: wgt::BufferAddress`

**Traits:** Error, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_core::binding_model::PipelineLayout

*Struct*

**Traits:** ResourceType

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **ParentDevice**
  - `fn device(self: &Self) -> &Arc<Device>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Labeled**
  - `fn label(self: &Self) -> &str`



## wgpu_core::binding_model::PipelineLayoutDescriptor

*Struct*

Describes a pipeline layout.

A `PipelineLayoutDescriptor` can be used to create a pipeline layout.

**Generic Parameters:**
- 'a
- BGL

**Fields:**
- `label: crate::Label<'a>` - Debug label of the pipeline layout.
- `bind_group_layouts: alloc::Cow<'a, [Option<BGL>]>` - Bind groups that this pipeline uses. The first entry will provide all the bindings for
- `immediate_size: u32` - The number of bytes of immediate data that are allocated for use

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_core::binding_model::RawBindGroupLayout

*Enum*

**Variants:**
- `Owning(core::mem::ManuallyDrop<alloc::boxed::Box<dyn hal::DynBindGroupLayout>>)`
- `RefDeviceEmptyBGL` - The empty BGL was created by the device and will be destroyed by the device.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::binding_model::ResolvedBindGroupDescriptor

*Type Alias*: `BindGroupDescriptor<'a, alloc::Arc<BindGroupLayout>, alloc::Arc<crate::Buffer>, alloc::Arc<crate::Sampler>, alloc::Arc<crate::TextureView>, alloc::Arc<crate::Tlas>, alloc::Arc<crate::ExternalTexture>>`

cbindgen:ignore



## wgpu_core::binding_model::ResolvedBindGroupEntry

*Type Alias*: `BindGroupEntry<'a, alloc::Arc<crate::Buffer>, alloc::Arc<crate::Sampler>, alloc::Arc<crate::TextureView>, alloc::Arc<crate::Tlas>, alloc::Arc<crate::ExternalTexture>>`

cbindgen:ignore



## wgpu_core::binding_model::ResolvedBindingResource

*Type Alias*: `BindingResource<'a, alloc::Arc<crate::Buffer>, alloc::Arc<crate::Sampler>, alloc::Arc<crate::TextureView>, alloc::Arc<crate::Tlas>, alloc::Arc<crate::ExternalTexture>>`



## wgpu_core::binding_model::ResolvedBufferBinding

*Type Alias*: `BufferBinding<alloc::Arc<crate::Buffer>>`



## wgpu_core::binding_model::ResolvedPipelineLayoutDescriptor

*Type Alias*: `PipelineLayoutDescriptor<'a, BGL>`

cbindgen:ignore



