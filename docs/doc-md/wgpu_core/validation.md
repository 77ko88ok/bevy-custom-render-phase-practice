**wgpu_core > validation**

# Module: validation

## Contents

**Modules**

- [`shader_io_deductions`](#shader_io_deductions)

**Structs**

- [`Interface`](#interface)
- [`InterfaceVar`](#interfacevar)
- [`NumericType`](#numerictype)
- [`PassthroughInterface`](#passthroughinterface)
- [`StageIo`](#stageio)

**Enums**

- [`BindingError`](#bindingerror)
- [`BindingLayoutSource`](#bindinglayoutsource)
- [`BindingTypeName`](#bindingtypename)
- [`FilteringError`](#filteringerror)
- [`InputError`](#inputerror)
- [`InvalidWorkgroupSizeError`](#invalidworkgroupsizeerror)
- [`ShaderMetaData`](#shadermetadata)
- [`ShaderStageForValidation`](#shaderstageforvalidation)
- [`StageError`](#stageerror) - Errors produced when validating a programmable stage of a pipeline.

**Functions**

- [`check_color_attachment_count`](#check_color_attachment_count)
- [`check_texture_format`](#check_texture_format) - Return true if the fragment `format` is covered by the provided `output`.
- [`validate_color_attachment_bytes_per_sample`](#validate_color_attachment_bytes_per_sample) - Validate a list of color attachment formats against `maxColorAttachmentBytesPerSample`.

---

## wgpu_core::validation::BindingError

*Enum*

**Variants:**
- `Missing`
- `Invisible`
- `WrongType{ binding: BindingTypeName, shader: BindingTypeName }`
- `WrongAddressSpace{ binding: naga::AddressSpace, shader: naga::AddressSpace }`
- `WrongBufferAddressSpace{ space: naga::AddressSpace }`
- `WrongBufferSize{ buffer_size: wgt::BufferSize, min_binding_size: wgt::BufferSize }`
- `WrongTextureViewDimension{ dim: naga::ImageDimension, is_array: bool, binding: wgt::BindingType }`
- `WrongTextureClass{ binding: naga::ImageClass, shader: naga::ImageClass }`
- `WrongSamplerComparison`
- `InconsistentlyDerivedType`
- `BadStorageFormat(wgt::TextureFormat)`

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



## wgpu_core::validation::BindingLayoutSource

*Enum*

**Variants:**
- `Derived(alloc::boxed::Box<arrayvec::ArrayVec<bgl::EntryMap, { hal::MAX_BIND_GROUPS }>>)` - The binding layout is derived from the pipeline layout.
- `Provided(alloc::sync::Arc<crate::binding_model::PipelineLayout>)` - The binding layout is provided by the user in BGLs.

**Methods:**

- `fn new_derived(limits: &wgt::Limits) -> Self`



## wgpu_core::validation::BindingTypeName

*Enum*

**Variants:**
- `Buffer`
- `Texture`
- `Sampler`
- `AccelerationStructure`
- `ExternalTexture`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(ty: &BindingType) -> BindingTypeName`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::validation::FilteringError

*Enum*

**Variants:**
- `Integer`
- `Float`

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



## wgpu_core::validation::InputError

*Enum*

**Variants:**
- `Missing`
- `WrongType(NumericType)`
- `InterpolationMismatch(Option<naga::Interpolation>)`
- `SamplingMismatch(Option<naga::Sampling>)`
- `WrongPerPrimitive{ pipeline_input: bool, shader: bool }`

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



## wgpu_core::validation::Interface

*Struct*

**Methods:**

- `fn new(module: &naga::Module, info: &naga::valid::ModuleInfo, limits: wgt::Limits) -> Self`
- `fn immediate_slots_required(self: &Self, stage: naga::ShaderStage, entry_point_name: &str) -> naga::valid::ImmediateSlots`
- `fn finalize_entry_point_name(self: &Self, stage: naga::ShaderStage, entry_point_name: Option<&str>) -> Result<String, StageError>`
- `fn check_stage(self: &Self, layouts: & mut BindingLayoutSource, shader_binding_sizes: & mut FastHashMap<naga::ResourceBinding, wgt::BufferSize>, entry_point_name: &str, shader_stage: ShaderStageForValidation, inputs: StageIo, primitive_topology: Option<wgt::PrimitiveTopology>) -> Result<StageIo, StageError>` - Among other things, this implements some validation logic defined by the WebGPU spec. at
- `fn fragment_uses_dual_source_blending(self: &Self, entry_point_name: &str) -> Result<bool, StageError>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::validation::InterfaceVar

*Struct*

**Fields:**
- `ty: NumericType`

**Methods:**

- `fn vertex_attribute(format: wgt::VertexFormat) -> Self`

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_core::validation::InvalidWorkgroupSizeError

*Enum*

**Variants:**
- `LimitExceeded{ dimensions: [u32; 3], per_dimension_limits: [u32; 3], per_dimension_limits_desc: &'static str, total: u32, total_limit: u32, total_limit_desc: &'static str }`
- `Zero{ dimensions: [u32; 3] }`

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::validation::NumericType

*Struct*

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_core::validation::PassthroughInterface

*Struct*

**Fields:**
- `entry_point_names: hashbrown::HashSet<alloc::String>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::validation::ShaderMetaData

*Enum*

**Variants:**
- `Interface(Interface)`
- `Passthrough(PassthroughInterface)`

**Methods:**

- `fn interface(self: &Self) -> Option<&Interface>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::validation::ShaderStageForValidation

*Enum*

**Variants:**
- `Vertex{ topology: wgt::PrimitiveTopology, compare_function: Option<wgt::CompareFunction> }`
- `Mesh`
- `Fragment{ dual_source_blending: bool, has_depth_attachment: bool }`
- `Compute`
- `Task`

**Methods:**

- `fn to_naga(self: &Self) -> naga::ShaderStage`
- `fn to_wgt_bit(self: &Self) -> wgt::ShaderStages`



## wgpu_core::validation::StageError

*Enum*

Errors produced when validating a programmable stage of a pipeline.

**Variants:**
- `InvalidWorkgroupSize(InvalidWorkgroupSizeError)`
- `MissingEntryPoint(alloc::String)`
- `Binding(naga::ResourceBinding, BindingError)`
- `Filtering{ texture: naga::ResourceBinding, sampler: naga::ResourceBinding, error: FilteringError }`
- `Input{ location: wgt::ShaderLocation, var: InterfaceVar, error: InputError }`
- `NoEntryPointFound`
- `MultipleEntryPointsFound`
- `InvalidResource(crate::resource::InvalidResourceError)`
- `VertexOutputLocationTooLarge{ location: u32, var: InterfaceVar, limit: u32, deductions: alloc::vec::Vec<shader_io_deductions::MaxVertexShaderOutputDeduction> }`
- `TooManyUserDefinedVertexOutputs{ num_found: u32, limit: u32, deductions: alloc::vec::Vec<shader_io_deductions::MaxVertexShaderOutputDeduction> }`
- `FragmentInputLocationTooLarge{ location: u32, var: InterfaceVar, limit: u32, deductions: alloc::vec::Vec<crate::validation::shader_io_deductions::MaxFragmentShaderInputDeduction> }`
- `TooManyUserDefinedFragmentInputs{ num_found: u32, limit: u32, deductions: alloc::vec::Vec<crate::validation::shader_io_deductions::MaxFragmentShaderInputDeduction> }`
- `ColorAttachmentLocationTooLarge{ location: u32, var: InterfaceVar, limit: u32 }`
- `TooManyMeshVertices{ limit: u32, value: u32 }`
- `TooManyMeshPrimitives{ limit: u32, value: u32 }`
- `TaskPayloadTooLarge{ limit: u32, value: u32 }`
- `TaskPayloadMustMatch{ input: Option<u32>, shader: Option<u32> }`
- `InvalidPrimitiveIndex`
- `MissingPrimitiveIndex`
- `DrawIdError`
- `InvalidDualSourceBlending`
- `MissingFragDepthAttachment`
- `PerVertexNotTriangles`
- `MeshTopologyMismatch`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: InvalidWorkgroupSizeError) -> Self`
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



## wgpu_core::validation::StageIo

*Struct*

**Fields:**
- `varyings: nt::FastHashMap<wgt::ShaderLocation, InterfaceVar>`
- `task_payload_size: Option<u32>` - This must match between mesh & task shaders
- `primitive_index: Option<bool>` - Fragment shaders cannot input primitive index on mesh shaders that don't output it on DX12.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## wgpu_core::validation::check_color_attachment_count

*Function*

```rust
fn check_color_attachment_count(num_attachments: usize, limit: u32) -> Result<(), crate::command::ColorAttachmentError>
```



## wgpu_core::validation::check_texture_format

*Function*

Return true if the fragment `format` is covered by the provided `output`.

```rust
fn check_texture_format(format: wgt::TextureFormat, output: &NumericType) -> Result<(), NumericType>
```



## Module: shader_io_deductions



## wgpu_core::validation::validate_color_attachment_bytes_per_sample

*Function*

Validate a list of color attachment formats against `maxColorAttachmentBytesPerSample`.

The color attachments can be from a render pass descriptor or a pipeline descriptor.

Implements <https://gpuweb.github.io/gpuweb/#abstract-opdef-calculating-color-attachment-bytes-per-sample>.

```rust
fn validate_color_attachment_bytes_per_sample<impl IntoIterator<Item = wgt::TextureFormat>>(attachment_formats: impl Trait, limit: u32) -> Result<(), crate::command::ColorAttachmentError>
```



