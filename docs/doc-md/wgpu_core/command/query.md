**wgpu_core > command > query**

# Module: command::query

## Contents

**Enums**

- [`QueryError`](#queryerror) - Error encountered when dealing with queries
- [`QueryUseError`](#queryuseerror) - Error encountered while trying to use queries
- [`ResolveError`](#resolveerror) - Error encountered while trying to resolve a query.
- [`SimplifiedQueryType`](#simplifiedquerytype)

---

## wgpu_core::command::query::QueryError

*Enum*

Error encountered when dealing with queries

**Variants:**
- `Device(crate::DeviceError)`
- `EncoderState(crate::EncoderStateError)`
- `MissingFeature(crate::MissingFeatures)`
- `Use(QueryUseError)`
- `Resolve(ResolveError)`
- `DestroyedResource(crate::DestroyedResourceError)`
- `InvalidResource(crate::InvalidResourceError)`

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: MissingFeatures) -> Self`
- **From**
  - `fn from(source: DestroyedResourceError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: EncoderStateError) -> Self`
- **From**
  - `fn from(source: ResolveError) -> Self`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **From**
  - `fn from(source: QueryUseError) -> Self`
- **From**
  - `fn from(source: InvalidResourceError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::command::query::QueryUseError

*Enum*

Error encountered while trying to use queries

**Variants:**
- `Device(crate::DeviceError)`
- `OutOfBounds{ query_index: u32, query_set_size: u32 }`
- `UsedTwiceInsideRenderpass{ query_index: u32 }`
- `AlreadyStarted{ active_query_index: u32, new_query_index: u32 }`
- `AlreadyStopped`
- `IncompatibleType{ set_type: SimplifiedQueryType, query_type: SimplifiedQueryType }`
- `MissingEnd{ query_type: SimplifiedQueryType }`
- `DestroyedResource(crate::DestroyedResourceError)`

**Trait Implementations:**

- **From**
  - `fn from(source: DestroyedResourceError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`



## wgpu_core::command::query::ResolveError

*Enum*

Error encountered while trying to resolve a query.

**Variants:**
- `MissingBufferUsage(crate::MissingBufferUsageError)`
- `BufferOffsetAlignment`
- `QueryOverrun{ start_query: u32, end_query: u64, query_set_size: u32 }`
- `BufferOverrun{ start_query: u32, end_query: u32, stride: u32, buffer_size: wgt::BufferAddress, buffer_start_offset: wgt::BufferAddress, bytes_used: wgt::BufferAddress }`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: MissingBufferUsageError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`



## wgpu_core::command::query::SimplifiedQueryType

*Enum*

**Variants:**
- `Occlusion`
- `Timestamp`
- `PipelineStatistics`

**Traits:** Copy, Eq

**Trait Implementations:**

- **From**
  - `fn from(q: wgt::QueryType) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



