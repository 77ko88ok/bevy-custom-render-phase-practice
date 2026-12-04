**wgpu_core > device > queue**

# Module: device::queue

## Contents

**Structs**

- [`Queue`](#queue)

**Enums**

- [`QueueSubmitError`](#queuesubmiterror)
- [`QueueWriteError`](#queuewriteerror)
- [`TempResource`](#tempresource) - A texture or buffer to be freed soon.

**Type Aliases**

- [`SubmittedWorkDoneClosure`](#submittedworkdoneclosure)

---

## wgpu_core::device::queue::Queue

*Struct*

**Methods:**

- `fn write_buffer(self: &Self, buffer: Arc<Buffer>, buffer_offset: wgt::BufferAddress, data: &[u8]) -> Result<(), QueueWriteError>`
- `fn create_staging_buffer(self: &Self, buffer_size: wgt::BufferSize) -> Result<(StagingBuffer, NonNull<u8>), QueueWriteError>`
- `fn write_staging_buffer(self: &Self, buffer: Fallible<Buffer>, buffer_offset: wgt::BufferAddress, staging_buffer: StagingBuffer) -> Result<(), QueueWriteError>`
- `fn validate_write_buffer(self: &Self, buffer: Fallible<Buffer>, buffer_offset: u64, buffer_size: wgt::BufferSize) -> Result<(), QueueWriteError>`
- `fn write_texture(self: &Self, destination: wgt::TexelCopyTextureInfo<Arc<Texture>>, data: &[u8], data_layout: &wgt::TexelCopyBufferLayout, size: &wgt::Extent3d) -> Result<(), QueueWriteError>`
- `fn flush_writes_for_buffer(self: &Self, buffer: &Arc<Buffer>, snatch_guard: SnatchGuard) -> Result<(), BufferAccessError>` - Flush `PendingWrites` if it contains a write to `buffer`.
- `fn submit(self: &Self, command_buffers: &[Arc<CommandBuffer>]) -> Result<SubmissionIndex, (SubmissionIndex, QueueSubmitError)>`
- `fn get_timestamp_period(self: &Self) -> f32`
- `fn on_submitted_work_done(self: &Self, closure: SubmittedWorkDoneClosure) -> Option<SubmissionIndex>` - `closure` is guaranteed to be called.
- `fn compact_blas(self: &Self, blas: &Arc<Blas>) -> Result<Arc<Blas>, CompactBlasError>`
- `fn present(self: &Self, surface: &Surface) -> Result<Status, SurfaceError>`

**Traits:** ResourceType

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **ParentDevice**
  - `fn device(self: &Self) -> &Arc<Device>`
- **Labeled**
  - `fn label(self: &Self) -> &str`



## wgpu_core::device::queue::QueueSubmitError

*Enum*

**Variants:**
- `Queue(crate::DeviceError)`
- `DestroyedResource(crate::DestroyedResourceError)`
- `BufferStillMapped(crate::ResourceErrorIdent)`
- `InvalidResource(crate::InvalidResourceError)`
- `CommandEncoder(crate::CommandEncoderError)`
- `ValidateAsActionsError(crate::ray_tracing::ValidateAsActionsError)`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: InvalidResourceError) -> Self`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: DestroyedResourceError) -> Self`
- **From**
  - `fn from(e: InvalidOrDestroyedResourceError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **From**
  - `fn from(source: CommandEncoderError) -> Self`
- **From**
  - `fn from(source: crate::ray_tracing::ValidateAsActionsError) -> Self`



## wgpu_core::device::queue::QueueWriteError

*Enum*

**Variants:**
- `Queue(crate::DeviceError)`
- `Transfer(crate::TransferError)`
- `MemoryInitFailure(crate::ClearError)`
- `DestroyedResource(crate::DestroyedResourceError)`
- `InvalidResource(crate::InvalidResourceError)`

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: DestroyedResourceError) -> Self`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **From**
  - `fn from(e: InvalidOrDestroyedResourceError) -> Self`
- **From**
  - `fn from(source: TransferError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(source: ClearError) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: InvalidResourceError) -> Self`



## wgpu_core::device::queue::SubmittedWorkDoneClosure

*Type Alias*: `alloc::boxed::Box<dyn FnOnce>`



## wgpu_core::device::queue::TempResource

*Enum*

A texture or buffer to be freed soon.

This is just a tagged raw texture or buffer, generally about to be added to
some other more specific container like:

- `PendingWrites::temp_resources`: resources used by queue writes and
  unmaps, waiting to be folded in with the next queue submission

- `ActiveSubmission::temp_resources`: temporary resources used by a queue
  submission, to be freed when it completes

**Variants:**
- `StagingBuffer(crate::FlushedStagingBuffer)`
- `ScratchBuffer(crate::scratch::ScratchBuffer)`
- `DestroyedBuffer(crate::DestroyedBuffer)`
- `DestroyedTexture(crate::DestroyedTexture)`
- `DestroyedQuerySet(crate::DestroyedQuerySet)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



