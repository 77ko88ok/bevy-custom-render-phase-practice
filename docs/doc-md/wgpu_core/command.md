**wgpu_core > command**

# Module: command

## Contents

**Modules**

- [`ffi`](#ffi) - Types that are useful for FFI bindings to `wgpu`.

**Structs**

- [`CommandBuffer`](#commandbuffer) - A buffer of commands to be submitted to the GPU for execution.
- [`CommandBufferMutable`](#commandbuffermutable) - The mutable state of a [`CommandBuffer`].
- [`PassStateError`](#passstateerror) - Variant of `EncoderStateError` that includes the pass scope.

**Enums**

- [`CommandEncoderError`](#commandencodererror)
- [`DebugGroupError`](#debuggrouperror)
- [`DrawCommandFamily`](#drawcommandfamily) - The type of draw command(indexed or not, or mesh shader)
- [`DrawKind`](#drawkind)
- [`EncoderStateError`](#encoderstateerror) - Errors related to the state of a command or pass encoder.
- [`EncodingApi`](#encodingapi) - The encoding API being used with a `CommandEncoder`.
- [`PassErrorScope`](#passerrorscope) - A command that can be recorded in a pass or bundle.
- [`TimestampWritesError`](#timestampwriteserror)

**Type Aliases**

- [`CopyExternalImageDestInfo`](#copyexternalimagedestinfo) - cbindgen:ignore
- [`TexelCopyBufferInfo`](#texelcopybufferinfo) - cbindgen:ignore
- [`TexelCopyTextureInfo`](#texelcopytextureinfo) - cbindgen:ignore

---

## wgpu_core::command::CommandBuffer

*Struct*

A buffer of commands to be submitted to the GPU for execution.

Once a command buffer is submitted to the queue, its contents are taken
to construct a [`BakedCommands`], whose contents eventually become the
property of the submission queue.

**Methods:**

- `fn take_finished(self: &Self) -> Result<CommandBufferMutable, CommandEncoderError>`

**Traits:** ResourceType, Send, Sync

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **ParentDevice**
  - `fn device(self: &Self) -> &Arc<Device>`
- **Labeled**
  - `fn label(self: &Self) -> &str`



## wgpu_core::command::CommandBufferMutable

*Struct*

The mutable state of a [`CommandBuffer`].



## wgpu_core::command::CommandEncoderError

*Enum*

**Variants:**
- `State(EncoderStateError)`
- `Device(crate::device::DeviceError)`
- `InvalidResource(crate::resource::InvalidResourceError)`
- `DestroyedResource(crate::resource::DestroyedResourceError)`
- `ResourceUsage(crate::track::ResourceUsageCompatibilityError)`
- `DebugGroupError(DebugGroupError)`
- `MissingFeatures(crate::device::MissingFeatures)`
- `Transfer(TransferError)`
- `Clear(ClearError)`
- `Query(QueryError)`
- `BuildAccelerationStructure(crate::ray_tracing::BuildAccelerationStructureError)`
- `TransitionResources(TransitionResourcesError)`
- `ComputePass(ComputePassError)`
- `RenderPass(RenderPassError)`

**Trait Implementations:**

- **From**
  - `fn from(source: InvalidResourceError) -> Self`
- **From**
  - `fn from(source: MissingFeatures) -> Self`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **From**
  - `fn from(source: QueryError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **From**
  - `fn from(source: DebugGroupError) -> Self`
- **From**
  - `fn from(err: InvalidOrDestroyedResourceError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: RenderPassError) -> Self`
- **From**
  - `fn from(source: EncoderStateError) -> Self`
- **From**
  - `fn from(source: DestroyedResourceError) -> Self`
- **From**
  - `fn from(source: BuildAccelerationStructureError) -> Self`
- **From**
  - `fn from(source: TransitionResourcesError) -> Self`
- **From**
  - `fn from(source: ClearError) -> Self`
- **From**
  - `fn from(source: TransferError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: ComputePassError) -> Self`



## wgpu_core::command::CopyExternalImageDestInfo

*Type Alias*: `ffi::CopyExternalImageDestInfo`

cbindgen:ignore



## wgpu_core::command::DebugGroupError

*Enum*

**Variants:**
- `InvalidPop`
- `MissingPop`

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



## wgpu_core::command::DrawCommandFamily

*Enum*

The type of draw command(indexed or not, or mesh shader)

**Variants:**
- `Draw`
- `DrawIndexed`
- `DrawMeshTasks`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_core::command::DrawKind

*Enum*

**Variants:**
- `Draw`
- `DrawIndirect`
- `MultiDrawIndirect`
- `MultiDrawIndirectCount`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::command::EncoderStateError

*Enum*

Errors related to the state of a command or pass encoder.

The exact behavior of these errors may change based on the resolution of
<https://github.com/gpuweb/gpuweb/issues/5207>.

**Variants:**
- `Invalid` - Used internally by wgpu functions to indicate the encoder already
- `Ended` - Returned immediately when an attempt is made to encode a command using
- `Locked` - Returned by a subsequent call to `encoder.finish()`, if there was an
- `Unlocked` - Returned when attempting to end a pass if the parent encoder is not
- `Submitted` - The command buffer has already been submitted.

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



## wgpu_core::command::EncodingApi

*Enum*

The encoding API being used with a `CommandEncoder`.

Mixing APIs on the same encoder is not allowed.

**Variants:**
- `Wgpu`
- `Raw`
- `Undecided`
- `InternalUse`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_core::command::PassErrorScope

*Enum*

A command that can be recorded in a pass or bundle.

This is used to provide context for errors during command recording.
[`MapPassErr`] is used as a helper to attach a `PassErrorScope` to
an error.

The [`PassErrorScope::Bundle`] and [`PassErrorScope::Pass`] variants
are used when the error occurs during the opening or closing of the
pass or bundle.

**Variants:**
- `Bundle`
- `Pass`
- `SetBindGroup`
- `SetPipelineRender`
- `SetPipelineCompute`
- `SetImmediate`
- `SetVertexBuffer`
- `SetIndexBuffer`
- `SetBlendConstant`
- `SetStencilReference`
- `SetViewport`
- `SetScissorRect`
- `Draw{ kind: DrawKind, family: DrawCommandFamily }`
- `WriteTimestamp`
- `BeginOcclusionQuery`
- `EndOcclusionQuery`
- `BeginPipelineStatisticsQuery`
- `EndPipelineStatisticsQuery`
- `TransitionResources`
- `ExecuteBundle`
- `Dispatch{ indirect: bool }`
- `PushDebugGroup`
- `PopDebugGroup`
- `InsertDebugMarker`

**Traits:** Copy, Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::command::PassStateError

*Struct*

Variant of `EncoderStateError` that includes the pass scope.

**Fields:**
- `scope: PassErrorScope`

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::command::TexelCopyBufferInfo

*Type Alias*: `ffi::TexelCopyBufferInfo`

cbindgen:ignore



## wgpu_core::command::TexelCopyTextureInfo

*Type Alias*: `ffi::TexelCopyTextureInfo`

cbindgen:ignore



## wgpu_core::command::TimestampWritesError

*Enum*

**Variants:**
- `IndicesEqual{ idx: u32 }`
- `IndicesMissing`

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



## Module: ffi

Types that are useful for FFI bindings to `wgpu`.



