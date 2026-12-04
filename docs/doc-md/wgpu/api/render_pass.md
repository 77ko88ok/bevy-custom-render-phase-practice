**wgpu > api > render_pass**

# Module: api::render_pass

## Contents

**Structs**

- [`RenderPass`](#renderpass) - In-progress recording of a render pass: a list of render commands in a [`CommandEncoder`].
- [`RenderPassColorAttachment`](#renderpasscolorattachment) - Describes a color attachment to a [`RenderPass`].
- [`RenderPassDepthStencilAttachment`](#renderpassdepthstencilattachment) - Describes a depth/stencil attachment to a [`RenderPass`].
- [`RenderPassDescriptor`](#renderpassdescriptor) - Describes the attachments of a render pass.
- [`RenderPassTimestampWrites`](#renderpasstimestampwrites) - Describes the timestamp writes of a render pass.

---

## wgpu::api::render_pass::RenderPass

*Struct*

In-progress recording of a render pass: a list of render commands in a [`CommandEncoder`].

It can be created with [`CommandEncoder::begin_render_pass()`], whose [`RenderPassDescriptor`]
specifies the attachments (textures) that will be rendered to.

Most of the methods on `RenderPass` serve one of two purposes, identifiable by their names:

* `draw_*()`: Drawing (that is, encoding a render command, which, when executed by the GPU, will
  rasterize something and execute shaders).
* `set_*()`: Setting part of the [render state](https://gpuweb.github.io/gpuweb/#renderstate)
  for future drawing commands.

A render pass may contain any number of drawing commands, and before/between each command the
render state may be updated however you wish; each drawing command will be executed using the
render state that has been set when the `draw_*()` function is called.

Corresponds to [WebGPU `GPURenderPassEncoder`](
https://gpuweb.github.io/gpuweb/#render-pass-encoder).

**Generic Parameters:**
- 'encoder

**Methods:**

- `fn set_immediates(self: & mut Self, offset: u32, data: &[u8])` - Set immediate data for subsequent draw calls.
- `fn forget_lifetime(self: Self) -> RenderPass<'static>` - Drops the lifetime relationship to the parent command encoder, making usage of
- `fn set_bind_group<'a, BG>(self: & mut Self, index: u32, bind_group: BG, offsets: &[DynamicOffset])` - Sets the active bind group for a given bind group index. The bind group layout
- `fn set_pipeline(self: & mut Self, pipeline: &RenderPipeline)` - Sets the active render pipeline.
- `fn set_blend_constant(self: & mut Self, color: Color)` - Sets the blend color as used by some of the blending modes.
- `fn set_index_buffer(self: & mut Self, buffer_slice: BufferSlice, index_format: IndexFormat)` - Sets the active index buffer.
- `fn set_vertex_buffer<'b, B>(self: & mut Self, slot: u32, buffer_slice: B)` - Assign a vertex buffer to a slot.
- `fn set_scissor_rect(self: & mut Self, x: u32, y: u32, width: u32, height: u32)` - Sets the scissor rectangle used during the rasterization stage.
- `fn set_viewport(self: & mut Self, x: f32, y: f32, w: f32, h: f32, min_depth: f32, max_depth: f32)` - Sets the viewport used during the rasterization stage to linearly map
- `fn set_stencil_reference(self: & mut Self, reference: u32)` - Sets the stencil reference.
- `fn insert_debug_marker(self: & mut Self, label: &str)` - Inserts debug marker.
- `fn push_debug_group(self: & mut Self, label: &str)` - Start record commands and group it into debug marker group.
- `fn pop_debug_group(self: & mut Self)` - Stops command recording and creates debug group.
- `fn draw(self: & mut Self, vertices: Range<u32>, instances: Range<u32>)` - Draws primitives from the active vertex buffer(s).
- `fn draw_indexed(self: & mut Self, indices: Range<u32>, base_vertex: i32, instances: Range<u32>)` - Draws indexed primitives using the active index buffer and the active vertex buffers.
- `fn draw_mesh_tasks(self: & mut Self, group_count_x: u32, group_count_y: u32, group_count_z: u32)` - Draws using a mesh pipeline.
- `fn draw_indirect(self: & mut Self, indirect_buffer: &Buffer, indirect_offset: BufferAddress)` - Draws primitives from the active vertex buffer(s) based on the contents of the `indirect_buffer`.
- `fn draw_indexed_indirect(self: & mut Self, indirect_buffer: &Buffer, indirect_offset: BufferAddress)` - Draws indexed primitives using the active index buffer and the active vertex buffers,
- `fn draw_mesh_tasks_indirect(self: & mut Self, indirect_buffer: &Buffer, indirect_offset: BufferAddress)` - Draws using a mesh pipeline,
- `fn map_buffer_on_submit<S, impl FnOnce(Result<(), BufferAsyncError>) + WasmNotSend + 'static>(self: &Self, buffer: &api::Buffer, mode: MapMode, bounds: S, callback: impl Trait)` - On submission, maps the buffer to host (CPU) memory, making it available
- `fn on_submitted_work_done<impl FnOnce() + Send + 'static>(self: &Self, callback: impl Trait)` - Registers a callback that is invoked when this command buffer’s work finishes
- `fn execute_bundles<'a, I>(self: & mut Self, render_bundles: I)` - Execute a [render bundle][RenderBundle], which is a set of pre-recorded commands
- `fn multi_draw_indirect(self: & mut Self, indirect_buffer: &Buffer, indirect_offset: BufferAddress, count: u32)` - Dispatches multiple draw calls from the active vertex buffer(s) based on the contents of the `indirect_buffer`.
- `fn multi_draw_indexed_indirect(self: & mut Self, indirect_buffer: &Buffer, indirect_offset: BufferAddress, count: u32)` - Dispatches multiple draw calls from the active index buffer and the active vertex buffers,
- `fn multi_draw_mesh_tasks_indirect(self: & mut Self, indirect_buffer: &Buffer, indirect_offset: BufferAddress, count: u32)` - Dispatches multiple draw calls based on the contents of the `indirect_buffer`.
- `fn write_timestamp(self: & mut Self, query_set: &QuerySet, query_index: u32)` - Issue a timestamp command at this point in the queue. The
- `fn begin_occlusion_query(self: & mut Self, query_index: u32)` - Start a occlusion query on this render pass. It can be ended with
- `fn end_occlusion_query(self: & mut Self)` - End the occlusion query on this render pass. It can be started with
- `fn begin_pipeline_statistics_query(self: & mut Self, query_set: &QuerySet, query_index: u32)` - Start a pipeline statistics query on this render pass. It can be ended with
- `fn end_pipeline_statistics_query(self: & mut Self)` - End the pipeline statistics query on this render pass. It can be started with
- `fn multi_draw_indirect_count(self: & mut Self, indirect_buffer: &Buffer, indirect_offset: BufferAddress, count_buffer: &Buffer, count_offset: BufferAddress, max_count: u32)` - Dispatches multiple draw calls from the active vertex buffer(s) based on the contents of the `indirect_buffer`.
- `fn multi_draw_indexed_indirect_count(self: & mut Self, indirect_buffer: &Buffer, indirect_offset: BufferAddress, count_buffer: &Buffer, count_offset: BufferAddress, max_count: u32)` - Dispatches multiple draw calls from the active index buffer and the active vertex buffers,
- `fn multi_draw_mesh_tasks_indirect_count(self: & mut Self, indirect_buffer: &Buffer, indirect_offset: BufferAddress, count_buffer: &Buffer, count_offset: BufferAddress, max_count: u32)` - Dispatches multiple draw calls based on the contents of the `indirect_buffer`. The count buffer is read to determine how many draws to issue.

**Traits:** Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **RenderEncoder**
  - `fn set_bind_group(self: & mut Self, index: u32, bind_group: Option<&'a BindGroup>, offsets: &[DynamicOffset])`
  - `fn set_pipeline(self: & mut Self, pipeline: &'a RenderPipeline)`
  - `fn set_index_buffer(self: & mut Self, buffer_slice: BufferSlice<'a>, index_format: IndexFormat)`
  - `fn set_vertex_buffer(self: & mut Self, slot: u32, buffer_slice: Option<BufferSlice<'a>>)`
  - `fn draw(self: & mut Self, vertices: Range<u32>, instances: Range<u32>)`
  - `fn draw_indexed(self: & mut Self, indices: Range<u32>, base_vertex: i32, instances: Range<u32>)`
  - `fn draw_indirect(self: & mut Self, indirect_buffer: &'a Buffer, indirect_offset: BufferAddress)`
  - `fn draw_indexed_indirect(self: & mut Self, indirect_buffer: &'a Buffer, indirect_offset: BufferAddress)`
  - `fn set_immediates(self: & mut Self, offset: u32, data: &[u8])`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`



## wgpu::api::render_pass::RenderPassColorAttachment

*Struct*

Describes a color attachment to a [`RenderPass`].

For use with [`RenderPassDescriptor`].

Corresponds to [WebGPU `GPURenderPassColorAttachment`](
https://gpuweb.github.io/gpuweb/#color-attachments).

**Generic Parameters:**
- 'tex

**Fields:**
- `view: &'tex TextureView` - The view to use as an attachment.
- `depth_slice: Option<u32>` - The depth slice index of a 3D view. It must not be provided if the view is not 3D.
- `resolve_target: Option<&'tex TextureView>` - The view that will receive the resolved output if multisampling is used.
- `ops: Operations<Color>` - What operations will be performed on this color attachment.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu::api::render_pass::RenderPassDepthStencilAttachment

*Struct*

Describes a depth/stencil attachment to a [`RenderPass`].

For use with [`RenderPassDescriptor`].

Corresponds to [WebGPU `GPURenderPassDepthStencilAttachment`](
https://gpuweb.github.io/gpuweb/#depth-stencil-attachments).

**Generic Parameters:**
- 'tex

**Fields:**
- `view: &'tex TextureView` - The view to use as an attachment.
- `depth_ops: Option<Operations<f32>>` - What operations will be performed on the depth part of the attachment.
- `stencil_ops: Option<Operations<u32>>` - What operations will be performed on the stencil part of the attachment.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu::api::render_pass::RenderPassDescriptor

*Struct*

Describes the attachments of a render pass.

For use with [`CommandEncoder::begin_render_pass`].

Corresponds to [WebGPU `GPURenderPassDescriptor`](
https://gpuweb.github.io/gpuweb/#dictdef-gpurenderpassdescriptor).

**Generic Parameters:**
- 'a

**Fields:**
- `label: Label<'a>` - Debug label of the render pass. This will show up in graphics debuggers for easy identification.
- `color_attachments: &'a [Option<RenderPassColorAttachment<'a>>]` - The color attachments of the render pass.
- `depth_stencil_attachment: Option<RenderPassDepthStencilAttachment<'a>>` - The depth and stencil attachment of the render pass, if any.
- `timestamp_writes: Option<RenderPassTimestampWrites<'a>>` - Defines which timestamp values will be written for this pass, and where to write them to.
- `occlusion_query_set: Option<&'a QuerySet>` - Defines where the occlusion query results will be stored for this pass.
- `multiview_mask: Option<core::num::NonZeroU32>` - The mask of multiview image layers to use for this render pass. For example, if you wish

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu::api::render_pass::RenderPassTimestampWrites

*Struct*

Describes the timestamp writes of a render pass.

For use with [`RenderPassDescriptor`].
At least one of [`Self::beginning_of_pass_write_index`] and [`Self::end_of_pass_write_index`]
must be `Some`.

Corresponds to [WebGPU `GPURenderPassTimestampWrite`](
https://gpuweb.github.io/gpuweb/#dictdef-gpurenderpasstimestampwrites).

**Generic Parameters:**
- 'a

**Fields:**
- `query_set: &'a QuerySet` - The query set to write to.
- `beginning_of_pass_write_index: Option<u32>` - The index of the query set at which a start timestamp of this pass is written, if any.
- `end_of_pass_write_index: Option<u32>` - The index of the query set at which an end timestamp of this pass is written, if any.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



