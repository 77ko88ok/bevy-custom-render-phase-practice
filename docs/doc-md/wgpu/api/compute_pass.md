**wgpu > api > compute_pass**

# Module: api::compute_pass

## Contents

**Structs**

- [`ComputePass`](#computepass) - In-progress recording of a compute pass.
- [`ComputePassDescriptor`](#computepassdescriptor) - Describes the attachments of a compute pass.
- [`ComputePassTimestampWrites`](#computepasstimestampwrites) - Describes the timestamp writes of a compute pass.

---

## wgpu::api::compute_pass::ComputePass

*Struct*

In-progress recording of a compute pass.

It can be created with [`CommandEncoder::begin_compute_pass`].

Corresponds to [WebGPU `GPUComputePassEncoder`](
https://gpuweb.github.io/gpuweb/#compute-pass-encoder).

**Generic Parameters:**
- 'encoder

**Methods:**

- `fn begin_pipeline_statistics_query(self: & mut Self, query_set: &QuerySet, query_index: u32)` - Start a pipeline statistics query on this compute pass. It can be ended with
- `fn end_pipeline_statistics_query(self: & mut Self)` - End the pipeline statistics query on this compute pass. It can be started with
- `fn set_immediates(self: & mut Self, offset: u32, data: &[u8])` - Set immediate data for subsequent dispatch calls.
- `fn write_timestamp(self: & mut Self, query_set: &QuerySet, query_index: u32)` - Issue a timestamp command at this point in the queue. The timestamp will be written to the specified query set, at the specified index.
- `fn forget_lifetime(self: Self) -> ComputePass<'static>` - Drops the lifetime relationship to the parent command encoder, making usage of
- `fn set_bind_group<'a, BG>(self: & mut Self, index: u32, bind_group: BG, offsets: &[DynamicOffset])` - Sets the active bind group for a given bind group index. The bind group layout
- `fn set_pipeline(self: & mut Self, pipeline: &ComputePipeline)` - Sets the active compute pipeline.
- `fn insert_debug_marker(self: & mut Self, label: &str)` - Inserts debug marker.
- `fn push_debug_group(self: & mut Self, label: &str)` - Start record commands and group it into debug marker group.
- `fn pop_debug_group(self: & mut Self)` - Stops command recording and creates debug group.
- `fn dispatch_workgroups(self: & mut Self, x: u32, y: u32, z: u32)` - Dispatches compute work operations.
- `fn dispatch_workgroups_indirect(self: & mut Self, indirect_buffer: &Buffer, indirect_offset: BufferAddress)` - Dispatches compute work operations, based on the contents of the `indirect_buffer`.
- `fn transition_resources<'a, impl Iterator<Item = wgt::BufferTransition<&'a Buffer>>, impl Iterator<Item = wgt::TextureTransition<&'a TextureView>>>(self: & mut Self, buffer_transitions: impl Trait, texture_transitions: impl Trait)` - Transition resources to an underlying hal resource state. Compute pass version of
- `fn map_buffer_on_submit<S, impl FnOnce(Result<(), BufferAsyncError>) + WasmNotSend + 'static>(self: &Self, buffer: &api::Buffer, mode: MapMode, bounds: S, callback: impl Trait)` - On submission, maps the buffer to host (CPU) memory, making it available
- `fn on_submitted_work_done<impl FnOnce() + Send + 'static>(self: &Self, callback: impl Trait)` - Registers a callback that is invoked when this command buffer’s work finishes

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`



## wgpu::api::compute_pass::ComputePassDescriptor

*Struct*

Describes the attachments of a compute pass.

For use with [`CommandEncoder::begin_compute_pass`].

Corresponds to [WebGPU `GPUComputePassDescriptor`](
https://gpuweb.github.io/gpuweb/#dictdef-gpucomputepassdescriptor).

**Generic Parameters:**
- 'a

**Fields:**
- `label: Label<'a>` - Debug label of the compute pass. This will show up in graphics debuggers for easy identification.
- `timestamp_writes: Option<ComputePassTimestampWrites<'a>>` - Defines which timestamp values will be written for this pass, and where to write them to.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## wgpu::api::compute_pass::ComputePassTimestampWrites

*Struct*

Describes the timestamp writes of a compute pass.

For use with [`ComputePassDescriptor`].
At least one of `beginning_of_pass_write_index` and `end_of_pass_write_index` must be `Some`.

Corresponds to [WebGPU `GPUComputePassTimestampWrites`](
https://gpuweb.github.io/gpuweb/#dictdef-gpucomputepasstimestampwrites).

**Generic Parameters:**
- 'a

**Fields:**
- `query_set: &'a QuerySet` - The query set to write to.
- `beginning_of_pass_write_index: Option<u32>` - The index of the query set at which a start timestamp of this pass is written, if any.
- `end_of_pass_write_index: Option<u32>` - The index of the query set at which an end timestamp of this pass is written, if any.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



