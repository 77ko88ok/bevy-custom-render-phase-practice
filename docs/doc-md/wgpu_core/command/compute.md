**wgpu_core > command > compute**

# Module: command::compute

## Contents

**Structs**

- [`ComputePass`](#computepass) - A pass's [encoder state](https://www.w3.org/TR/webgpu/#encoder-state) and
- [`ComputePassDescriptor`](#computepassdescriptor)
- [`ComputePassError`](#computepasserror) - Error encountered when performing a compute pass, stored for later reporting

**Enums**

- [`ComputePassErrorInner`](#computepasserrorinner) - Error encountered when performing a compute pass.
- [`DispatchError`](#dispatcherror)

**Type Aliases**

- [`ComputeBasePass`](#computebasepass)

---

## wgpu_core::command::compute::ComputeBasePass

*Type Alias*: `crate::BasePass<crate::compute_command::ArcComputeCommand, ComputePassError>`



## wgpu_core::command::compute::ComputePass

*Struct*

A pass's [encoder state](https://www.w3.org/TR/webgpu/#encoder-state) and
its validity are two distinct conditions, i.e., the full matrix of
(open, ended) x (valid, invalid) is possible.

The presence or absence of the `parent` `Option` indicates the pass's state.
The presence or absence of an error in `base.error` indicates the pass's
validity.

**Methods:**

- `fn label(self: &Self) -> Option<&str>`

**Traits:** ResourceType

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## wgpu_core::command::compute::ComputePassDescriptor

*Struct*

**Generic Parameters:**
- 'a
- PTW

**Fields:**
- `label: crate::Label<'a>`
- `timestamp_writes: Option<PTW>` - Defines where and when timestamp values will be written for this pass.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::command::compute::ComputePassError

*Struct*

Error encountered when performing a compute pass, stored for later reporting
when encoding ends.

**Fields:**
- `scope: crate::PassErrorScope`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`



## wgpu_core::command::compute::ComputePassErrorInner

*Enum*

Error encountered when performing a compute pass.

**Variants:**
- `Device(crate::DeviceError)`
- `EncoderState(crate::EncoderStateError)`
- `InvalidParentEncoder`
- `DebugGroupError(crate::DebugGroupError)`
- `BindGroupIndexOutOfRange(pass::BindGroupIndexOutOfRange)`
- `DestroyedResource(crate::DestroyedResourceError)`
- `UnalignedIndirectBufferOffset(wgt::BufferAddress)`
- `IndirectBufferOverrun{ args_size: u64, offset: u64, buffer_size: u64 }`
- `ResourceUsageCompatibility(crate::ResourceUsageCompatibilityError)`
- `MissingBufferUsage(crate::MissingBufferUsageError)`
- `Dispatch(DispatchError)`
- `Bind(crate::BindError)`
- `ImmediateData(crate::ImmediateUploadError)`
- `QueryUse(crate::QueryUseError)`
- `TransitionResources(crate::TransitionResourcesError)`
- `MissingFeatures(crate::MissingFeatures)`
- `MissingDownlevelFlags(crate::MissingDownlevelFlags)`
- `PassEnded`
- `InvalidResource(crate::InvalidResourceError)`
- `TimestampWrites(crate::TimestampWritesError)`
- `InvalidValuesOffset(pass::InvalidValuesOffset)`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: DebugGroupError) -> Self`
- **From**
  - `fn from(source: QueryUseError) -> Self`
- **From**
  - `fn from(source: MissingDownlevelFlags) -> Self`
- **From**
  - `fn from(source: ImmediateUploadError) -> Self`
- **From**
  - `fn from(source: DispatchError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: EncoderStateError) -> Self`
- **From**
  - `fn from(source: MissingBufferUsageError) -> Self`
- **From**
  - `fn from(source: MissingFeatures) -> Self`
- **From**
  - `fn from(source: BindError) -> Self`
- **From**
  - `fn from(source: TimestampWritesError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **From**
  - `fn from(source: DestroyedResourceError) -> Self`
- **From**
  - `fn from(source: TransitionResourcesError) -> Self`
- **From**
  - `fn from(source: InvalidResourceError) -> Self`



## wgpu_core::command::compute::DispatchError

*Enum*

**Variants:**
- `MissingPipeline(pass::MissingPipeline)`
- `IncompatibleBindGroup(alloc::boxed::Box<crate::BinderError>)`
- `InvalidGroupSize{ current: [u32; 3], limit: u32 }`
- `BindingSizeTooSmall(crate::LateMinBufferBindingSizeMismatch)`
- `MissingImmediateData{ missing: naga::valid::ImmediateSlots }`

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: LateMinBufferBindingSizeMismatch) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: Box<BinderError>) -> Self`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



