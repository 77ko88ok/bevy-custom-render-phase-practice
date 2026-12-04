**bevy_render > render_phase > draw_state**

# Module: render_phase::draw_state

## Contents

**Structs**

- [`TrackedRenderPass`](#trackedrenderpass) - A [`RenderPass`], which tracks the current pipeline state to skip redundant operations.

---

## bevy_render::render_phase::draw_state::TrackedRenderPass

*Struct*

A [`RenderPass`], which tracks the current pipeline state to skip redundant operations.

It is used to set the current [`RenderPipeline`], [`BindGroup`]s and [`Buffer`]s.
After all requirements are specified, draw calls can be issued.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(device: &RenderDevice, pass: RenderPass<'a>) -> Self` - Tracks the supplied render pass.
- `fn wgpu_pass(self: & mut Self) -> & mut RenderPass<'a>` - Returns the wgpu [`RenderPass`].
- `fn set_render_pipeline(self: & mut Self, pipeline: &'a RenderPipeline)` - Sets the active [`RenderPipeline`].
- `fn set_bind_group(self: & mut Self, index: usize, bind_group: &'a BindGroup, dynamic_uniform_indices: &[u32])` - Sets the active bind group for a given bind group index. The bind group layout
- `fn set_vertex_buffer(self: & mut Self, slot_index: usize, buffer_slice: BufferSlice<'a>)` - Assign a vertex buffer to a slot.
- `fn set_index_buffer(self: & mut Self, buffer_slice: BufferSlice<'a>, index_format: IndexFormat)` - Sets the active index buffer.
- `fn draw(self: & mut Self, vertices: Range<u32>, instances: Range<u32>)` - Draws primitives from the active vertex buffer(s).
- `fn draw_mesh_tasks(self: & mut Self, group_count_x: u32, group_count_y: u32, group_count_z: u32)` - Draws using a mesh pipeline.
- `fn draw_mesh_tasks_indirect(self: & mut Self, indirect_buffer: &Buffer, indirect_offset: u64)` - Draws using a mesh pipeline, based on the contents of the `indirect_buffer`
- `fn multi_draw_mesh_tasks_indirect(self: & mut Self, indirect_buffer: &'a Buffer, indirect_offset: u64, count: u32)` - Dispatches multiple draw calls based on the contents of the `indirect_buffer`. `count` draw calls are issued.
- `fn multi_draw_mesh_tasks_indirect_count(self: & mut Self, indirect_buffer: &'a Buffer, indirect_offset: u64, count_buffer: &'a Buffer, count_offset: u64, max_count: u32)` - Dispatches multiple draw calls based on the contents of the `indirect_buffer`. The count buffer is read to determine how many draws to issue.
- `fn draw_indexed(self: & mut Self, indices: Range<u32>, base_vertex: i32, instances: Range<u32>)` - Draws indexed primitives using the active index buffer and the active vertex buffer(s).
- `fn draw_indirect(self: & mut Self, indirect_buffer: &'a Buffer, indirect_offset: u64)` - Draws primitives from the active vertex buffer(s) based on the contents of the
- `fn draw_indexed_indirect(self: & mut Self, indirect_buffer: &'a Buffer, indirect_offset: u64)` - Draws indexed primitives using the active index buffer and the active vertex buffers,
- `fn multi_draw_indirect(self: & mut Self, indirect_buffer: &'a Buffer, indirect_offset: u64, count: u32)` - Dispatches multiple draw calls from the active vertex buffer(s) based on the contents of the
- `fn multi_draw_indirect_count(self: & mut Self, indirect_buffer: &'a Buffer, indirect_offset: u64, count_buffer: &'a Buffer, count_offset: u64, max_count: u32)` - Dispatches multiple draw calls from the active vertex buffer(s) based on the contents of
- `fn multi_draw_indexed_indirect(self: & mut Self, indirect_buffer: &'a Buffer, indirect_offset: u64, count: u32)` - Dispatches multiple draw calls from the active index buffer and the active vertex buffers,
- `fn multi_draw_indexed_indirect_count(self: & mut Self, indirect_buffer: &'a Buffer, indirect_offset: u64, count_buffer: &'a Buffer, count_offset: u64, max_count: u32)` - Dispatches multiple draw calls from the active index buffer and the active vertex buffers,
- `fn set_stencil_reference(self: & mut Self, reference: u32)` - Sets the stencil reference.
- `fn set_scissor_rect(self: & mut Self, x: u32, y: u32, width: u32, height: u32)` - Sets the scissor region.
- `fn set_immediates(self: & mut Self, offset: u32, data: &[u8])` - Set immediates data.
- `fn set_viewport(self: & mut Self, x: f32, y: f32, width: f32, height: f32, min_depth: f32, max_depth: f32)` - Set the rendering viewport.
- `fn set_camera_viewport(self: & mut Self, viewport: &Viewport)` - Set the rendering viewport to the given camera [`Viewport`].
- `fn insert_debug_marker(self: & mut Self, label: &str)` - Insert a single debug marker.
- `fn push_debug_group(self: & mut Self, label: &str)` - Start a new debug group.
- `fn pop_debug_group(self: & mut Self)` - End the current debug group.
- `fn set_blend_constant(self: & mut Self, color: LinearRgba)` - Sets the blend color as used by some of the blending modes.



