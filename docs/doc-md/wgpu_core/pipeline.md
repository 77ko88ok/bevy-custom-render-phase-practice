**wgpu_core > pipeline**

# Module: pipeline

## Contents

**Structs**

- [`ComputePipeline`](#computepipeline)
- [`ComputePipelineDescriptor`](#computepipelinedescriptor) - Describes a compute pipeline.
- [`ComputePipelineState`](#computepipelinestate)
- [`FragmentState`](#fragmentstate) - Describes fragment processing in a render pipeline.
- [`MeshPipelineDescriptor`](#meshpipelinedescriptor) - Describes a mesh shader pipeline.
- [`MeshState`](#meshstate) - Describes the mesh shader in a mesh shader pipeline.
- [`PipelineCache`](#pipelinecache)
- [`PipelineCacheDescriptor`](#pipelinecachedescriptor)
- [`PipelineFlags`](#pipelineflags)
- [`ProgrammableStageDescriptor`](#programmablestagedescriptor) - Describes a programmable pipeline stage.
- [`RenderPipeline`](#renderpipeline)
- [`RenderPipelineDescriptor`](#renderpipelinedescriptor) - Describes a render (graphics) pipeline.
- [`ShaderModule`](#shadermodule)
- [`ShaderModuleDescriptor`](#shadermoduledescriptor)
- [`TaskState`](#taskstate) - Describes the task shader in a mesh shader pipeline.
- [`VertexBufferLayout`](#vertexbufferlayout) - Describes how the vertex buffer is interpreted.
- [`VertexState`](#vertexstate) - Describes the vertex process in a render pipeline.
- [`VertexStep`](#vertexstep) - How a render pipeline will retrieve attributes from a particular vertex buffer.

**Enums**

- [`ColorStateError`](#colorstateerror)
- [`CreateComputePipelineError`](#createcomputepipelineerror)
- [`CreatePipelineCacheError`](#createpipelinecacheerror)
- [`CreateRenderPipelineError`](#createrenderpipelineerror)
- [`CreateShaderModuleError`](#createshadermoduleerror)
- [`DepthStencilStateError`](#depthstencilstateerror)
- [`ImplicitLayoutError`](#implicitlayouterror)
- [`ShaderModuleSource`](#shadermodulesource)

**Type Aliases**

- [`ImplicitBindGroupCount`](#implicitbindgroupcount) - Number of implicit bind groups derived at pipeline creation.
- [`ResolvedComputePipelineDescriptor`](#resolvedcomputepipelinedescriptor) - cbindgen:ignore
- [`ResolvedFragmentState`](#resolvedfragmentstate) - cbindgen:ignore
- [`ResolvedGeneralRenderPipelineDescriptor`](#resolvedgeneralrenderpipelinedescriptor) - Not a public API. For use by `player` only.
- [`ResolvedMeshState`](#resolvedmeshstate)
- [`ResolvedProgrammableStageDescriptor`](#resolvedprogrammablestagedescriptor) - cbindgen:ignore
- [`ResolvedTaskState`](#resolvedtaskstate)
- [`ResolvedVertexState`](#resolvedvertexstate) - cbindgen:ignore
- [`ShaderModuleDescriptorPassthrough`](#shadermoduledescriptorpassthrough)

---

## wgpu_core::pipeline::ColorStateError

*Enum*

**Variants:**
- `FormatNotRenderable(wgt::TextureFormat)`
- `FormatNotBlendable(wgt::TextureFormat)`
- `FormatNotColor(wgt::TextureFormat)`
- `InvalidSampleCount(u32, wgt::TextureFormat, alloc::vec::Vec<u32>, alloc::vec::Vec<u32>)`
- `IncompatibleFormat{ pipeline: validation::NumericType, shader: validation::NumericType }`
- `InvalidWriteMask(wgt::ColorWrites)`
- `BlendFactorOnUnsupportedTarget{ factor: wgt::BlendFactor, target: u32 }`
- `InvalidMinMaxBlendFactor{ factor: wgt::BlendFactor, target: u32 }`

**Traits:** Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## wgpu_core::pipeline::ComputePipeline

*Struct*

**Methods:**

- `fn get_bind_group_layout_inner(self: &Arc<Self>, index: u32) -> Result<Arc<BindGroupLayout>, GetBindGroupLayoutError>`
- `fn get_bind_group_layout(self: &Arc<Self>, index: u32) -> (Arc<BindGroupLayout>, Option<GetBindGroupLayoutError>)`

**Traits:** ResourceType

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Labeled**
  - `fn label(self: &Self) -> &str`
- **Drop**
  - `fn drop(self: & mut Self)`
- **ParentDevice**
  - `fn device(self: &Self) -> &Arc<Device>`



## wgpu_core::pipeline::ComputePipelineDescriptor

*Struct*

Describes a compute pipeline.

**Generic Parameters:**
- 'a
- PLL
- SM
- PLC

**Fields:**
- `label: crate::Label<'a>`
- `layout: Option<PLL>` - The layout of bind groups for this pipeline.
- `stage: ProgrammableStageDescriptor<'a, SM>` - The compiled compute stage and its entry point.
- `cache: Option<PLC>` - The pipeline cache to use when creating this pipeline.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::pipeline::ComputePipelineState

*Struct*

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::pipeline::CreateComputePipelineError

*Enum*

**Variants:**
- `Device(crate::DeviceError)`
- `Implicit(ImplicitLayoutError)`
- `Stage(validation::StageError)`
- `Internal(alloc::string::String)`
- `PipelineConstants(alloc::string::String)`
- `MissingDownlevelFlags(crate::MissingDownlevelFlags)`
- `InvalidResource(crate::InvalidResourceError)`

**Trait Implementations:**

- **From**
  - `fn from(source: MissingDownlevelFlags) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: InvalidResourceError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: validation::StageError) -> Self`
- **From**
  - `fn from(source: ImplicitLayoutError) -> Self`



## wgpu_core::pipeline::CreatePipelineCacheError

*Enum*

**Variants:**
- `Device(crate::DeviceError)`
- `Validation(PipelineCacheValidationError)`
- `MissingFeatures(crate::MissingFeatures)`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: MissingFeatures) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: PipelineCacheValidationError) -> Self`
- **From**
  - `fn from(source: DeviceError) -> Self`



## wgpu_core::pipeline::CreateRenderPipelineError

*Enum*

**Variants:**
- `ColorAttachment(crate::command::ColorAttachmentError)`
- `Device(crate::DeviceError)`
- `Implicit(ImplicitLayoutError)`
- `ColorState(u8, ColorStateError)`
- `DepthStencilState(DepthStencilStateError)`
- `InvalidSampleCount(u32)`
- `TooManyVertexBuffers{ given: u32, limit: u32 }`
- `TooManyBindGroupsPlusVertexBuffers{ given: u32, limit: u32 }`
- `TooManyBuffersAndAccelerationStructuresInVertexStage{ given: u32, limit: u32 }`
- `TooManyVertexAttributes{ given: u32, limit: u32 }`
- `VertexAttributeLocationTooLarge{ given: u32, limit: u32 }`
- `VertexStrideTooLarge{ index: u32, given: u32, limit: u32 }`
- `VertexAttributeStrideTooLarge{ location: wgt::ShaderLocation, given: u32, limit: u32 }`
- `UnalignedVertexStride{ index: u32, stride: wgt::BufferAddress }`
- `InvalidVertexAttributeOffset{ location: wgt::ShaderLocation, offset: wgt::BufferAddress }`
- `ShaderLocationClash(u32)`
- `StripIndexFormatForNonStripTopology{ strip_index_format: Option<wgt::IndexFormat>, topology: wgt::PrimitiveTopology }`
- `ConservativeRasterizationNonFillPolygonMode`
- `MissingFeatures(crate::MissingFeatures)`
- `MissingDownlevelFlags(crate::MissingDownlevelFlags)`
- `Stage{ stage: wgt::ShaderStages, error: validation::StageError }`
- `Internal{ stage: wgt::ShaderStages, error: alloc::string::String }`
- `PipelineConstants{ stage: wgt::ShaderStages, error: alloc::string::String }`
- `UnalignedShader{ group: u32, binding: u32, size: u64 }`
- `DualSourceBlendingWithMultipleColorTargets{ count: usize }`
- `NoTargetSpecified`
- `InvalidResource(crate::InvalidResourceError)`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: ColorAttachmentError) -> Self`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: ImplicitLayoutError) -> Self`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **From**
  - `fn from(source: DepthStencilStateError) -> Self`
- **From**
  - `fn from(source: MissingDownlevelFlags) -> Self`
- **From**
  - `fn from(source: MissingFeatures) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: InvalidResourceError) -> Self`



## wgpu_core::pipeline::CreateShaderModuleError

*Enum*

**Variants:**
- `Parsing(naga::error::ShaderError<naga::front::wgsl::ParseError>)`
- `Generation`
- `Device(crate::DeviceError)`
- `Validation(naga::error::ShaderError<naga::WithSpan<naga::valid::ValidationError>>)`
- `MissingFeatures(crate::MissingFeatures)`
- `InvalidGroupIndex{ bind: naga::ResourceBinding, group: u32, limit: u32 }`
- `NotCompiledForBackend`
- `IncorrectPassthroughEntryPointCount`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **From**
  - `fn from(source: MissingFeatures) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: ShaderError<naga::WithSpan<naga::valid::ValidationError>>) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: ShaderError<naga::front::wgsl::ParseError>) -> Self`



## wgpu_core::pipeline::DepthStencilStateError

*Enum*

**Variants:**
- `FormatNotRenderable(wgt::TextureFormat)`
- `FormatNotDepthOrStencil(wgt::TextureFormat)`
- `FormatNotDepth(wgt::TextureFormat)`
- `FormatNotStencil(wgt::TextureFormat)`
- `InvalidSampleCount(u32, wgt::TextureFormat, alloc::vec::Vec<u32>, alloc::vec::Vec<u32>)`
- `DepthBiasWithIncompatibleTopology(wgt::PrimitiveTopology)`
- `MissingDepthCompare(wgt::TextureFormat)`
- `MissingDepthWriteEnabled(wgt::TextureFormat)`

**Traits:** Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## wgpu_core::pipeline::FragmentState

*Struct*

Describes fragment processing in a render pipeline.

**Generic Parameters:**
- 'a
- SM

**Fields:**
- `stage: ProgrammableStageDescriptor<'a, SM>` - The compiled fragment stage and its entry point.
- `targets: alloc::Cow<'a, [Option<wgt::ColorTargetState>]>` - The effect of draw calls on the color aspect of the output target.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::pipeline::ImplicitBindGroupCount

*Type Alias*: `u8`

Number of implicit bind groups derived at pipeline creation.



## wgpu_core::pipeline::ImplicitLayoutError

*Enum*

**Variants:**
- `ReflectionError(wgt::ShaderStages)`
- `BindGroup(crate::CreateBindGroupLayoutError)`
- `Pipeline(crate::CreatePipelineLayoutError)`
- `Passthrough(wgt::ShaderStages)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **From**
  - `fn from(source: CreatePipelineLayoutError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(source: CreateBindGroupLayoutError) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`



## wgpu_core::pipeline::MeshPipelineDescriptor

*Struct*

Describes a mesh shader pipeline.

**Generic Parameters:**
- 'a
- PLL
- SM
- PLC

**Fields:**
- `label: crate::Label<'a>`
- `layout: Option<PLL>` - The layout of bind groups for this pipeline.
- `task: Option<TaskState<'a, SM>>` - The task processing state for this pipeline.
- `mesh: MeshState<'a, SM>` - The mesh processing state for this pipeline
- `primitive: wgt::PrimitiveState` - The properties of the pipeline at the primitive assembly and rasterization level.
- `depth_stencil: Option<wgt::DepthStencilState>` - The effect of draw calls on the depth and stencil aspects of the output target, if any.
- `multisample: wgt::MultisampleState` - The multi-sampling properties of the pipeline.
- `fragment: Option<FragmentState<'a, SM>>` - The fragment processing state for this pipeline.
- `multiview: Option<core::num::NonZeroU32>` - If the pipeline will be used with a multiview render pass, this indicates how many array
- `cache: Option<PLC>` - The pipeline cache to use when creating this pipeline.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::pipeline::MeshState

*Struct*

Describes the mesh shader in a mesh shader pipeline.

**Generic Parameters:**
- 'a
- SM

**Fields:**
- `stage: ProgrammableStageDescriptor<'a, SM>` - The compiled mesh stage and its entry point.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::pipeline::PipelineCache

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



## wgpu_core::pipeline::PipelineCacheDescriptor

*Struct*

**Generic Parameters:**
- 'a

**Fields:**
- `label: crate::Label<'a>`
- `data: Option<alloc::Cow<'a, [u8]>>`
- `fallback: bool`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::pipeline::PipelineFlags

*Struct*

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
- `fn iter(self: &Self) -> $crate::iter::Iter<PipelineFlags>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<PipelineFlags>` - Yield a set of contained named flags values.

**Traits:** PublicFlags, Copy, Eq

**Trait Implementations:**

- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> PipelineFlags`
  - `fn all_named() -> PipelineFlags`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **BitOr**
  - `fn bitor(self: Self, other: PipelineFlags) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`



## wgpu_core::pipeline::ProgrammableStageDescriptor

*Struct*

Describes a programmable pipeline stage.

**Generic Parameters:**
- 'a
- SM

**Fields:**
- `module: SM` - The compiled shader module for this stage.
- `entry_point: Option<alloc::Cow<'a, str>>` - The name of the entry point in the compiled shader. The name is selected using the
- `constants: naga::back::PipelineConstants` - Specifies the values of pipeline-overridable constants in the shader module.
- `zero_initialize_workgroup_memory: bool` - Whether workgroup scoped memory will be initialized with zero values for this stage.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::pipeline::RenderPipeline

*Struct*

**Methods:**

- `fn get_bind_group_layout_inner(self: &Arc<Self>, index: u32) -> Result<Arc<BindGroupLayout>, GetBindGroupLayoutError>`
- `fn get_bind_group_layout(self: &Arc<Self>, index: u32) -> (Arc<BindGroupLayout>, Option<GetBindGroupLayoutError>)`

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



## wgpu_core::pipeline::RenderPipelineDescriptor

*Struct*

Describes a render (graphics) pipeline.

**Generic Parameters:**
- 'a
- PLL
- SM
- PLC

**Fields:**
- `label: crate::Label<'a>`
- `layout: Option<PLL>` - The layout of bind groups for this pipeline.
- `vertex: VertexState<'a, SM>` - The vertex processing state for this pipeline.
- `primitive: wgt::PrimitiveState` - The properties of the pipeline at the primitive assembly and rasterization level.
- `depth_stencil: Option<wgt::DepthStencilState>` - The effect of draw calls on the depth and stencil aspects of the output target, if any.
- `multisample: wgt::MultisampleState` - The multi-sampling properties of the pipeline.
- `fragment: Option<FragmentState<'a, SM>>` - The fragment processing state for this pipeline.
- `multiview_mask: Option<core::num::NonZeroU32>` - If the pipeline will be used with a multiview render pass, this indicates how many array
- `cache: Option<PLC>` - The pipeline cache to use when creating this pipeline.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::pipeline::ResolvedComputePipelineDescriptor

*Type Alias*: `ComputePipelineDescriptor<'a, alloc::sync::Arc<crate::PipelineLayout>, alloc::sync::Arc<ShaderModule>, alloc::sync::Arc<PipelineCache>>`

cbindgen:ignore



## wgpu_core::pipeline::ResolvedFragmentState

*Type Alias*: `FragmentState<'a, alloc::sync::Arc<ShaderModule>>`

cbindgen:ignore



## wgpu_core::pipeline::ResolvedGeneralRenderPipelineDescriptor

*Type Alias*: `GeneralRenderPipelineDescriptor<'a, alloc::sync::Arc<crate::PipelineLayout>, alloc::sync::Arc<ShaderModule>, alloc::sync::Arc<PipelineCache>>`

Not a public API. For use by `player` only.

cbindgen:ignore



## wgpu_core::pipeline::ResolvedMeshState

*Type Alias*: `MeshState<'a, alloc::sync::Arc<ShaderModule>>`



## wgpu_core::pipeline::ResolvedProgrammableStageDescriptor

*Type Alias*: `ProgrammableStageDescriptor<'a, alloc::sync::Arc<ShaderModule>>`

cbindgen:ignore



## wgpu_core::pipeline::ResolvedTaskState

*Type Alias*: `TaskState<'a, alloc::sync::Arc<ShaderModule>>`



## wgpu_core::pipeline::ResolvedVertexState

*Type Alias*: `VertexState<'a, alloc::sync::Arc<ShaderModule>>`

cbindgen:ignore



## wgpu_core::pipeline::ShaderModule

*Struct*

**Traits:** ResourceType

**Trait Implementations:**

- **ParentDevice**
  - `fn device(self: &Self) -> &Arc<Device>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Labeled**
  - `fn label(self: &Self) -> &str`
- **Drop**
  - `fn drop(self: & mut Self)`



## wgpu_core::pipeline::ShaderModuleDescriptor

*Struct*

**Generic Parameters:**
- 'a

**Fields:**
- `label: crate::Label<'a>`
- `runtime_checks: wgt::ShaderRuntimeChecks`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::pipeline::ShaderModuleDescriptorPassthrough

*Type Alias*: `wgt::CreateShaderModuleDescriptorPassthrough<'a, crate::Label<'a>>`



## wgpu_core::pipeline::ShaderModuleSource

*Enum*

**Generic Parameters:**
- 'a

**Variants:**
- `Wgsl(alloc::Cow<'a, str>)`
- `Naga(alloc::Cow<'static, naga::Module>)`



## wgpu_core::pipeline::TaskState

*Struct*

Describes the task shader in a mesh shader pipeline.

**Generic Parameters:**
- 'a
- SM

**Fields:**
- `stage: ProgrammableStageDescriptor<'a, SM>` - The compiled task stage and its entry point.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::pipeline::VertexBufferLayout

*Struct*

Describes how the vertex buffer is interpreted.

**Generic Parameters:**
- 'a

**Fields:**
- `array_stride: wgt::BufferAddress` - The stride, in bytes, between elements of this buffer.
- `step_mode: wgt::VertexStepMode` - How often this vertex buffer is "stepped" forward.
- `attributes: alloc::Cow<'a, [wgt::VertexAttribute]>` - The list of attributes which comprise a single vertex.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## wgpu_core::pipeline::VertexState

*Struct*

Describes the vertex process in a render pipeline.

**Generic Parameters:**
- 'a
- SM

**Fields:**
- `stage: ProgrammableStageDescriptor<'a, SM>` - The compiled vertex stage and its entry point.
- `buffers: alloc::Cow<'a, [Option<VertexBufferLayout<'a>>]>` - The format of any vertex buffers used with this pipeline.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::pipeline::VertexStep

*Struct*

How a render pipeline will retrieve attributes from a particular vertex buffer.

**Fields:**
- `stride: wgt::BufferAddress` - The byte stride in the buffer between one attribute value and the next.
- `last_stride: wgt::BufferAddress` - The byte size required to fit the last vertex in the stream.
- `mode: wgt::VertexStepMode` - Whether the buffer is indexed by vertex number or instance number.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



