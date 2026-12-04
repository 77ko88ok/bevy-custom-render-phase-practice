**wgpu_hal > noop > command**

# Module: noop::command

## Contents

**Structs**

- [`CommandBuffer`](#commandbuffer) - Command buffer type, which performs double duty as the command encoder type too.

---

## wgpu_hal::noop::command::CommandBuffer

*Struct*

Command buffer type, which performs double duty as the command encoder type too.

**Traits:** DynCommandBuffer

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **CommandEncoder**
  - `fn begin_encoding(self: & mut Self, label: crate::Label) -> Result<(), crate::DeviceError>`
  - `fn discard_encoding(self: & mut Self)`
  - `fn end_encoding(self: & mut Self) -> Result<CommandBuffer, crate::DeviceError>`
  - `fn reset_all<I>(self: & mut Self, command_buffers: I)`
  - `fn transition_buffers<'a, T>(self: & mut Self, barriers: T)`
  - `fn transition_textures<'a, T>(self: & mut Self, barriers: T)`
  - `fn clear_buffer(self: & mut Self, buffer: &Buffer, range: crate::MemoryRange)`
  - `fn copy_buffer_to_buffer<T>(self: & mut Self, src: &Buffer, dst: &Buffer, regions: T)`
  - `fn copy_texture_to_texture<T>(self: & mut Self, src: &Resource, src_usage: wgt::TextureUses, dst: &Resource, regions: T)`
  - `fn copy_buffer_to_texture<T>(self: & mut Self, src: &Buffer, dst: &Resource, regions: T)`
  - `fn copy_texture_to_buffer<T>(self: & mut Self, src: &Resource, src_usage: wgt::TextureUses, dst: &Buffer, regions: T)`
  - `fn begin_query(self: & mut Self, set: &Resource, index: u32)`
  - `fn end_query(self: & mut Self, set: &Resource, index: u32)`
  - `fn write_timestamp(self: & mut Self, set: &Resource, index: u32)`
  - `fn read_acceleration_structure_compact_size(self: & mut Self, acceleration_structure: &Resource, buf: &Buffer)`
  - `fn reset_queries(self: & mut Self, set: &Resource, range: Range<u32>)`
  - `fn copy_query_results(self: & mut Self, set: &Resource, range: Range<u32>, buffer: &Buffer, offset: wgt::BufferAddress, stride: wgt::BufferSize)`
  - `fn begin_render_pass(self: & mut Self, desc: &crate::RenderPassDescriptor<Resource, Resource>) -> Result<(), crate::DeviceError>`
  - `fn end_render_pass(self: & mut Self)`
  - `fn set_bind_group(self: & mut Self, layout: &Resource, index: u32, group: &Resource, dynamic_offsets: &[wgt::DynamicOffset])`
  - `fn set_immediates(self: & mut Self, layout: &Resource, offset_bytes: u32, data: &[u32])`
  - `fn insert_debug_marker(self: & mut Self, label: &str)`
  - `fn begin_debug_marker(self: & mut Self, group_label: &str)`
  - `fn end_debug_marker(self: & mut Self)`
  - `fn set_render_pipeline(self: & mut Self, pipeline: &Resource)`
  - `fn set_index_buffer<'a>(self: & mut Self, binding: crate::BufferBinding<'a, Buffer>, format: wgt::IndexFormat)`
  - `fn set_vertex_buffer<'a>(self: & mut Self, index: u32, binding: crate::BufferBinding<'a, Buffer>)`
  - `fn set_viewport(self: & mut Self, rect: &crate::Rect<f32>, depth_range: Range<f32>)`
  - `fn set_scissor_rect(self: & mut Self, rect: &crate::Rect<u32>)`
  - `fn set_stencil_reference(self: & mut Self, value: u32)`
  - `fn set_blend_constants(self: & mut Self, color: &[f32; 4])`
  - `fn draw(self: & mut Self, first_vertex: u32, vertex_count: u32, first_instance: u32, instance_count: u32)`
  - `fn draw_indexed(self: & mut Self, first_index: u32, index_count: u32, base_vertex: i32, first_instance: u32, instance_count: u32)`
  - `fn draw_mesh_tasks(self: & mut Self, group_count_x: u32, group_count_y: u32, group_count_z: u32)`
  - `fn draw_indirect(self: & mut Self, buffer: &Buffer, offset: wgt::BufferAddress, draw_count: u32)`
  - `fn draw_indexed_indirect(self: & mut Self, buffer: &Buffer, offset: wgt::BufferAddress, draw_count: u32)`
  - `fn draw_mesh_tasks_indirect(self: & mut Self, buffer: &<<Self as >::A as crate::Api>::Buffer, offset: wgt::BufferAddress, draw_count: u32)`
  - `fn draw_indirect_count(self: & mut Self, buffer: &Buffer, offset: wgt::BufferAddress, count_buffer: &Buffer, count_offset: wgt::BufferAddress, max_count: u32)`
  - `fn draw_indexed_indirect_count(self: & mut Self, buffer: &Buffer, offset: wgt::BufferAddress, count_buffer: &Buffer, count_offset: wgt::BufferAddress, max_count: u32)`
  - `fn draw_mesh_tasks_indirect_count(self: & mut Self, buffer: &<<Self as >::A as crate::Api>::Buffer, offset: wgt::BufferAddress, count_buffer: &<<Self as >::A as crate::Api>::Buffer, count_offset: wgt::BufferAddress, max_count: u32)`
  - `fn begin_compute_pass(self: & mut Self, desc: &crate::ComputePassDescriptor<Resource>)`
  - `fn end_compute_pass(self: & mut Self)`
  - `fn set_compute_pipeline(self: & mut Self, pipeline: &Resource)`
  - `fn dispatch_workgroups(self: & mut Self, count: [u32; 3])`
  - `fn dispatch_workgroups_indirect(self: & mut Self, buffer: &Buffer, offset: wgt::BufferAddress)`
  - `fn build_acceleration_structures<'a, T>(self: & mut Self, _descriptor_count: u32, descriptors: T)`
  - `fn place_acceleration_structure_barrier(self: & mut Self, _barriers: crate::AccelerationStructureBarrier)`
  - `fn copy_acceleration_structure_to_acceleration_structure(self: & mut Self, src: &Resource, dst: &Resource, copy: wgt::AccelerationStructureCopy)`
  - `fn set_acceleration_structure_dependencies(command_buffers: &[&CommandBuffer], dependencies: &[&Resource])`
  - `fn begin_ray_tracing_pass(self: & mut Self, _desc: &crate::RayTracingPassDescriptor)`
  - `fn end_ray_tracing_pass(self: & mut Self)`
  - `fn set_ray_tracing_pipeline(self: & mut Self, _pipeline: &<<Self as >::A as crate::Api>::RayTracingPipeline)`
  - `fn trace_rays(self: & mut Self, _count: [u32; 3], _ray_generation_group_data: crate::PipelineGroupData<Buffer>, _miss_group_data: crate::PipelineGroupData<Buffer>, _intersection_group_data: crate::PipelineGroupData<Buffer>)`
- **DynResource**
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`



