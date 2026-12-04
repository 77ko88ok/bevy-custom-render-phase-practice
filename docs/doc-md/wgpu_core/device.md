**wgpu_core > device**

# Module: device

## Contents

**Modules**

- [`global`](#global)
- [`queue`](#queue)
- [`ray_tracing`](#ray_tracing)
- [`resource`](#resource)

**Structs**

- [`DeviceLostInvocation`](#devicelostinvocation)
- [`DeviceMismatch`](#devicemismatch)
- [`MissingDownlevelFlags`](#missingdownlevelflags)
- [`MissingFeatures`](#missingfeatures)
- [`UserClosures`](#userclosures)

**Enums**

- [`DeviceError`](#deviceerror)
- [`HostMap`](#hostmap)
- [`RenderPassCompatibilityError`](#renderpasscompatibilityerror)

**Constants**

- [`SHADER_STAGE_COUNT`](#shader_stage_count)

**Type Aliases**

- [`BufferMapPendingClosure`](#buffermappendingclosure)
- [`DeviceDescriptor`](#devicedescriptor)
- [`DeviceLostClosure`](#devicelostclosure)

---

## wgpu_core::device::BufferMapPendingClosure

*Type Alias*: `(crate::BufferMapOperation, crate::BufferAccessResult)`



## wgpu_core::device::DeviceDescriptor

*Type Alias*: `wgt::DeviceDescriptor<crate::Label<'a>>`



## wgpu_core::device::DeviceError

*Enum*

**Variants:**
- `Lost`
- `OutOfMemory`
- `DeviceMismatch(alloc::boxed::Box<DeviceMismatch>)`

**Methods:**

- `fn from_hal(error: hal::DeviceError) -> Self` - Only use this function in contexts where there is no `Device`.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: Box<DeviceMismatch>) -> Self`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`



## wgpu_core::device::DeviceLostClosure

*Type Alias*: `alloc::boxed::Box<dyn FnOnce>`



## wgpu_core::device::DeviceLostInvocation

*Struct*



## wgpu_core::device::DeviceMismatch

*Struct*

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> Result<(), fmt::Error>`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::device::HostMap

*Enum*

**Variants:**
- `Read`
- `Write`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_core::device::MissingDownlevelFlags

*Struct*

**Tuple Struct**: `(wgt::DownlevelFlags)`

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



## wgpu_core::device::MissingFeatures

*Struct*

**Tuple Struct**: `(wgt::Features)`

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



## wgpu_core::device::RenderPassCompatibilityError

*Enum*

**Variants:**
- `IncompatibleColorAttachment{ indices: alloc::vec::Vec<usize>, expected: alloc::vec::Vec<Option<wgt::TextureFormat>>, actual: alloc::vec::Vec<Option<wgt::TextureFormat>>, res: crate::ResourceErrorIdent }`
- `IncompatibleDepthStencilAttachment{ expected: Option<wgt::TextureFormat>, actual: Option<wgt::TextureFormat>, res: crate::ResourceErrorIdent }`
- `IncompatibleSampleCount{ expected: u32, actual: u32, res: crate::ResourceErrorIdent }`
- `IncompatibleMultiview{ expected: Option<core::num::NonZeroU32>, actual: Option<core::num::NonZeroU32>, res: crate::ResourceErrorIdent }`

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



## wgpu_core::device::SHADER_STAGE_COUNT

*Constant*: `usize`



## wgpu_core::device::UserClosures

*Struct*

**Fields:**
- `mappings: alloc::vec::Vec<BufferMapPendingClosure>`
- `blas_compact_ready: alloc::vec::Vec<crate::ray_tracing::BlasCompactReadyPendingClosure>`
- `submissions: smallvec::SmallVec<[queue::SubmittedWorkDoneClosure; 1]>`
- `device_lost_invocations: smallvec::SmallVec<[DeviceLostInvocation; 1]>`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## Module: global



## Module: queue



## Module: ray_tracing



## Module: resource



