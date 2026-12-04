**wgpu_core > global**

# Module: global

## Contents

**Structs**

- [`Global`](#global)
- [`GlobalReport`](#globalreport)

---

## wgpu_core::global::Global

*Struct*

**Fields:**
- `instance: crate::Instance`

**Methods:**

- `fn command_encoder_begin_compute_pass(self: &Self, encoder_id: id::CommandEncoderId, desc: &ComputePassDescriptor) -> (ComputePass, Option<CommandEncoderError>)` - Creates a compute pass.
- `fn command_encoder_begin_compute_pass_with_id(self: &Self, encoder_id: id::CommandEncoderId, desc: &ComputePassDescriptor, id_in: Option<id::ComputePassEncoderId>) -> (id::ComputePassEncoderId, Option<CommandEncoderError>)`
- `fn compute_pass_end(self: &Self, pass: & mut ComputePass) -> Result<(), EncoderStateError>`
- `fn compute_pass_end_with_id(self: &Self, pass_id: id::ComputePassEncoderId) -> Result<(), EncoderStateError>`
- `fn compute_pass_drop(self: &Self, pass_id: id::ComputePassEncoderId)`
- `fn adapter_request_device(self: &Self, adapter_id: AdapterId, desc: &DeviceDescriptor, device_id_in: Option<DeviceId>, queue_id_in: Option<QueueId>) -> Result<(DeviceId, QueueId), RequestDeviceError>`
- `fn create_device_from_hal(self: &Self, adapter_id: AdapterId, hal_device: hal::DynOpenDevice, desc: &DeviceDescriptor, device_id_in: Option<DeviceId>, queue_id_in: Option<QueueId>) -> Result<(DeviceId, QueueId), RequestDeviceError>` - # Safety
- `fn surface_get_current_texture(self: &Self, surface_id: id::SurfaceId, texture_id_in: Option<id::TextureId>) -> Result<SurfaceOutput, SurfaceError>`
- `fn surface_present(self: &Self, surface_id: id::SurfaceId) -> Result<Status, SurfaceError>`
- `fn surface_texture_discard(self: &Self, surface_id: id::SurfaceId) -> Result<(), SurfaceError>`
- `fn surface_texture_release(self: &Self, surface_id: id::SurfaceId) -> Result<(), SurfaceError>`
- `fn adapter_is_surface_supported(self: &Self, adapter_id: AdapterId, surface_id: SurfaceId) -> bool`
- `fn surface_get_capabilities(self: &Self, surface_id: SurfaceId, adapter_id: AdapterId) -> Result<wgt::SurfaceCapabilities, instance::GetSurfaceSupportError>`
- `fn surface_display_hdr_info(self: &Self, surface_id: SurfaceId, adapter_id: AdapterId) -> wgt::DisplayHdrInfo` - Returns the HDR and luminance characteristics of the display backing
- `fn device_features(self: &Self, device_id: DeviceId) -> wgt::Features`
- `fn device_limits(self: &Self, device_id: DeviceId) -> wgt::Limits`
- `fn device_adapter_info(self: &Self, device_id: DeviceId) -> wgt::AdapterInfo`
- `fn device_downlevel_properties(self: &Self, device_id: DeviceId) -> wgt::DownlevelCapabilities`
- `fn device_create_buffer(self: &Self, device_id: DeviceId, desc: &resource::BufferDescriptor, id_in: Option<id::BufferId>) -> (id::BufferId, Option<CreateBufferError>)`
- `fn create_buffer_error(self: &Self, id_in: Option<id::BufferId>, desc: &resource::BufferDescriptor)` - Assign `id_in` an error with the given `label`.
- `fn create_render_bundle_error(self: &Self, id_in: Option<id::RenderBundleId>, desc: &command::RenderBundleDescriptor)` - Assign `id_in` an error with the given `label`.
- `fn create_texture_error(self: &Self, device_id: DeviceId, id_in: Option<id::TextureId>, desc: &resource::TextureDescriptor) -> id::TextureId` - Assign `id_in` an error with the given `label`.
- `fn create_external_texture_error(self: &Self, id_in: Option<id::ExternalTextureId>, desc: &resource::ExternalTextureDescriptor)` - Assign `id_in` an error with the given `label`.
- `fn create_bind_group_layout_error(self: &Self, device_id: DeviceId, id_in: Option<id::BindGroupLayoutId>, label: Option<Cow<str>>)` - Assign `id_in` an error with the given `label`.
- `fn buffer_destroy(self: &Self, buffer_id: id::BufferId)`
- `fn buffer_drop(self: &Self, buffer_id: id::BufferId)`
- `fn device_create_texture(self: &Self, device_id: DeviceId, desc: &resource::TextureDescriptor, id_in: Option<id::TextureId>) -> (id::TextureId, Option<resource::CreateTextureError>)`
- `fn create_texture_from_hal(self: &Self, hal_texture: Box<dyn hal::DynTexture>, device_id: DeviceId, desc: &resource::TextureDescriptor, initial_state: wgt::TextureUses, id_in: Option<id::TextureId>) -> (id::TextureId, Option<resource::CreateTextureError>)` - # Safety
- `fn create_buffer_from_hal<A>(self: &Self, hal_buffer: <A as >::Buffer, device_id: DeviceId, desc: &resource::BufferDescriptor, id_in: Option<id::BufferId>) -> (id::BufferId, Option<CreateBufferError>)` - # Safety
- `fn texture_destroy(self: &Self, texture_id: id::TextureId)`
- `fn texture_drop(self: &Self, texture_id: id::TextureId)`
- `fn texture_create_view(self: &Self, texture_id: id::TextureId, desc: &resource::TextureViewDescriptor, id_in: Option<id::TextureViewId>) -> (id::TextureViewId, Option<resource::CreateTextureViewError>)`
- `fn texture_view_drop(self: &Self, texture_view_id: id::TextureViewId)`
- `fn device_create_external_texture(self: &Self, device_id: DeviceId, desc: &resource::ExternalTextureDescriptor, planes: &[id::TextureViewId], id_in: Option<id::ExternalTextureId>) -> (id::ExternalTextureId, Option<resource::CreateExternalTextureError>)`
- `fn external_texture_destroy(self: &Self, external_texture_id: id::ExternalTextureId)`
- `fn external_texture_drop(self: &Self, external_texture_id: id::ExternalTextureId)`
- `fn device_create_sampler(self: &Self, device_id: DeviceId, desc: &resource::SamplerDescriptor, id_in: Option<id::SamplerId>) -> (id::SamplerId, Option<resource::CreateSamplerError>)`
- `fn sampler_drop(self: &Self, sampler_id: id::SamplerId)`
- `fn device_create_bind_group_layout(self: &Self, device_id: DeviceId, desc: &binding_model::BindGroupLayoutDescriptor, id_in: Option<id::BindGroupLayoutId>) -> (id::BindGroupLayoutId, Option<binding_model::CreateBindGroupLayoutError>)`
- `fn bind_group_layout_drop(self: &Self, bind_group_layout_id: id::BindGroupLayoutId)`
- `fn device_create_pipeline_layout(self: &Self, device_id: DeviceId, desc: &binding_model::PipelineLayoutDescriptor, id_in: Option<id::PipelineLayoutId>) -> (id::PipelineLayoutId, Option<binding_model::CreatePipelineLayoutError>)`
- `fn pipeline_layout_drop(self: &Self, pipeline_layout_id: id::PipelineLayoutId)`
- `fn device_create_bind_group(self: &Self, device_id: DeviceId, desc: &binding_model::BindGroupDescriptor, id_in: Option<id::BindGroupId>) -> (id::BindGroupId, Option<binding_model::CreateBindGroupError>)`
- `fn bind_group_drop(self: &Self, bind_group_id: id::BindGroupId)`
- `fn device_create_shader_module(self: &Self, device_id: DeviceId, desc: &pipeline::ShaderModuleDescriptor, source: pipeline::ShaderModuleSource, id_in: Option<id::ShaderModuleId>) -> (id::ShaderModuleId, Option<pipeline::CreateShaderModuleError>)` - Create a shader module with the given `source`.
- `fn device_create_shader_module_passthrough(self: &Self, device_id: DeviceId, desc: &pipeline::ShaderModuleDescriptorPassthrough, id_in: Option<id::ShaderModuleId>) -> (id::ShaderModuleId, Option<pipeline::CreateShaderModuleError>)` - # Safety
- `fn shader_module_drop(self: &Self, shader_module_id: id::ShaderModuleId)`
- `fn device_create_command_encoder(self: &Self, device_id: DeviceId, desc: &wgt::CommandEncoderDescriptor<Label>, id_in: Option<id::CommandEncoderId>) -> (id::CommandEncoderId, Option<DeviceError>)`
- `fn command_encoder_drop(self: &Self, command_encoder_id: id::CommandEncoderId)`
- `fn command_buffer_drop(self: &Self, command_buffer_id: id::CommandBufferId)`
- `fn device_create_render_bundle_encoder(self: &Self, device_id: DeviceId, desc: &command::RenderBundleEncoderDescriptor) -> (Box<command::RenderBundleEncoder>, Option<command::CreateRenderBundleError>)`
- `fn device_create_render_bundle_encoder_with_id(self: &Self, device_id: DeviceId, desc: &command::RenderBundleEncoderDescriptor, id_in: Option<id::RenderBundleEncoderId>) -> (id::RenderBundleEncoderId, Option<command::CreateRenderBundleError>)`
- `fn render_bundle_encoder_finish(self: &Self, bundle_encoder: & mut command::RenderBundleEncoder, desc: &command::RenderBundleDescriptor, id_in: Option<id::RenderBundleId>) -> (id::RenderBundleId, Option<command::RenderBundleError>)`
- `fn render_bundle_encoder_finish_with_id(self: &Self, render_bundle_encoder_id: id::RenderBundleEncoderId, desc: &command::RenderBundleDescriptor, id_in: Option<id::RenderBundleId>) -> (id::RenderBundleId, Option<command::RenderBundleError>)`
- `fn render_bundle_encoder_drop(self: &Self, render_bundle_encoder_id: id::RenderBundleEncoderId)`
- `fn render_bundle_drop(self: &Self, render_bundle_id: id::RenderBundleId)`
- `fn device_create_query_set(self: &Self, device_id: DeviceId, desc: &resource::QuerySetDescriptor, id_in: Option<id::QuerySetId>) -> (id::QuerySetId, Option<resource::CreateQuerySetError>)`
- `fn query_set_destroy(self: &Self, query_set_id: id::QuerySetId)`
- `fn query_set_drop(self: &Self, query_set_id: id::QuerySetId)`
- `fn device_create_render_pipeline(self: &Self, device_id: DeviceId, desc: &pipeline::RenderPipelineDescriptor, id_in: Option<id::RenderPipelineId>) -> (id::RenderPipelineId, Option<pipeline::CreateRenderPipelineError>)`
- `fn device_create_mesh_pipeline(self: &Self, device_id: DeviceId, desc: &pipeline::MeshPipelineDescriptor, id_in: Option<id::RenderPipelineId>) -> (id::RenderPipelineId, Option<pipeline::CreateRenderPipelineError>)`
- `fn render_pipeline_get_bind_group_layout(self: &Self, pipeline_id: id::RenderPipelineId, index: u32, id_in: Option<id::BindGroupLayoutId>) -> (id::BindGroupLayoutId, Option<binding_model::GetBindGroupLayoutError>)` - Get an ID of one of the bind group layouts. The ID adds a refcount,
- `fn render_pipeline_drop(self: &Self, render_pipeline_id: id::RenderPipelineId)`
- `fn device_create_compute_pipeline(self: &Self, device_id: DeviceId, desc: &pipeline::ComputePipelineDescriptor, id_in: Option<id::ComputePipelineId>) -> (id::ComputePipelineId, Option<pipeline::CreateComputePipelineError>)`
- `fn compute_pipeline_get_bind_group_layout(self: &Self, pipeline_id: id::ComputePipelineId, index: u32, id_in: Option<id::BindGroupLayoutId>) -> (id::BindGroupLayoutId, Option<binding_model::GetBindGroupLayoutError>)` - Get an ID of one of the bind group layouts. The ID adds a refcount,
- `fn compute_pipeline_drop(self: &Self, compute_pipeline_id: id::ComputePipelineId)`
- `fn device_create_pipeline_cache(self: &Self, device_id: DeviceId, desc: &pipeline::PipelineCacheDescriptor, id_in: Option<id::PipelineCacheId>) -> (id::PipelineCacheId, Option<pipeline::CreatePipelineCacheError>)` - # Safety
- `fn pipeline_cache_drop(self: &Self, pipeline_cache_id: id::PipelineCacheId)`
- `fn surface_configure(self: &Self, surface_id: SurfaceId, device_id: DeviceId, config: &wgt::SurfaceConfiguration<Vec<TextureFormat>>) -> Option<present::ConfigureSurfaceError>`
- `fn device_poll(self: &Self, device_id: DeviceId, poll_type: wgt::PollType<crate::SubmissionIndex>) -> Result<wgt::PollStatus, WaitIdleError>` - Check `device_id` for freeable resources and completed buffer mappings.
- `fn poll_all_devices(self: &Self, force_wait: bool) -> Result<bool, WaitIdleError>` - Poll all devices on all backends.
- `fn device_start_graphics_debugger_capture(self: &Self, device_id: DeviceId)` - # Safety
- `fn device_stop_graphics_debugger_capture(self: &Self, device_id: DeviceId)` - # Safety
- `fn pipeline_cache_get_data(self: &Self, id: id::PipelineCacheId) -> Option<Vec<u8>>`
- `fn device_drop(self: &Self, device_id: DeviceId)`
- `fn device_set_device_lost_closure(self: &Self, device_id: DeviceId, device_lost_closure: DeviceLostClosure)` - `device_lost_closure` might never be called.
- `fn device_destroy(self: &Self, device_id: DeviceId)`
- `fn device_get_internal_counters(self: &Self, device_id: DeviceId) -> wgt::InternalCounters`
- `fn device_generate_allocator_report(self: &Self, device_id: DeviceId) -> Option<wgt::AllocatorReport>`
- `fn queue_drop(self: &Self, queue_id: QueueId)`
- `fn buffer_map_async(self: &Self, buffer_id: id::BufferId, offset: BufferAddress, size: Option<BufferAddress>, op: BufferMapOperation) -> Result<crate::SubmissionIndex, BufferAccessError>` - `op.callback` is always called, even in case of errors.
- `fn buffer_get_mapped_range(self: &Self, buffer_id: id::BufferId, offset: BufferAddress, size: Option<BufferAddress>) -> Result<(NonNull<u8>, u64), BufferAccessError>`
- `fn buffer_unmap(self: &Self, buffer_id: id::BufferId) -> BufferAccessResult`
- `fn render_pass_set_bind_group(self: &Self, pass: & mut RenderPass, index: u32, bind_group_id: Option<id::BindGroupId>, offsets: &[DynamicOffset]) -> Result<(), PassStateError>`
- `fn render_pass_set_bind_group_with_id(self: &Self, pass: id::RenderPassEncoderId, index: u32, bind_group_id: Option<id::BindGroupId>, offsets: &[DynamicOffset]) -> Result<(), PassStateError>`
- `fn render_pass_set_pipeline(self: &Self, pass: & mut RenderPass, pipeline_id: id::RenderPipelineId) -> Result<(), PassStateError>`
- `fn render_pass_set_pipeline_with_id(self: &Self, pass: id::RenderPassEncoderId, pipeline_id: id::RenderPipelineId) -> Result<(), PassStateError>`
- `fn render_pass_set_index_buffer(self: &Self, pass: & mut RenderPass, buffer_id: id::BufferId, index_format: IndexFormat, offset: BufferAddress, size: Option<BufferSize>) -> Result<(), PassStateError>`
- `fn render_pass_set_index_buffer_with_id(self: &Self, pass: id::RenderPassEncoderId, buffer_id: id::BufferId, index_format: IndexFormat, offset: BufferAddress, size: Option<BufferSize>) -> Result<(), PassStateError>`
- `fn render_pass_set_vertex_buffer(self: &Self, pass: & mut RenderPass, slot: u32, buffer_id: Option<id::BufferId>, offset: BufferAddress, size: Option<BufferSize>) -> Result<(), PassStateError>`
- `fn render_pass_set_vertex_buffer_with_id(self: &Self, pass: id::RenderPassEncoderId, slot: u32, buffer_id: Option<id::BufferId>, offset: BufferAddress, size: Option<BufferSize>) -> Result<(), PassStateError>`
- `fn render_pass_set_blend_constant(self: &Self, pass: & mut RenderPass, color: Color) -> Result<(), PassStateError>`
- `fn render_pass_set_blend_constant_with_id(self: &Self, pass: id::RenderPassEncoderId, color: Color) -> Result<(), PassStateError>`
- `fn render_pass_set_stencil_reference(self: &Self, pass: & mut RenderPass, value: u32) -> Result<(), PassStateError>`
- `fn render_pass_set_stencil_reference_with_id(self: &Self, pass: id::RenderPassEncoderId, value: u32) -> Result<(), PassStateError>`
- `fn render_pass_set_viewport(self: &Self, pass: & mut RenderPass, x: f32, y: f32, w: f32, h: f32, depth_min: f32, depth_max: f32) -> Result<(), PassStateError>`
- `fn render_pass_set_viewport_with_id(self: &Self, pass: id::RenderPassEncoderId, x: f32, y: f32, w: f32, h: f32, depth_min: f32, depth_max: f32) -> Result<(), PassStateError>`
- `fn render_pass_set_scissor_rect(self: &Self, pass: & mut RenderPass, x: u32, y: u32, w: u32, h: u32) -> Result<(), PassStateError>`
- `fn render_pass_set_scissor_rect_with_id(self: &Self, pass: id::RenderPassEncoderId, x: u32, y: u32, w: u32, h: u32) -> Result<(), PassStateError>`
- `fn render_pass_set_immediates(self: &Self, pass: & mut RenderPass, offset: u32, data: &[u8]) -> Result<(), PassStateError>`
- `fn render_pass_set_immediates_with_id(self: &Self, pass: id::RenderPassEncoderId, offset: u32, data: &[u8]) -> Result<(), PassStateError>`
- `fn render_pass_draw(self: &Self, pass: & mut RenderPass, vertex_count: u32, instance_count: u32, first_vertex: u32, first_instance: u32) -> Result<(), PassStateError>`
- `fn render_pass_draw_with_id(self: &Self, pass: id::RenderPassEncoderId, vertex_count: u32, instance_count: u32, first_vertex: u32, first_instance: u32) -> Result<(), PassStateError>`
- `fn render_pass_draw_indexed(self: &Self, pass: & mut RenderPass, index_count: u32, instance_count: u32, first_index: u32, base_vertex: i32, first_instance: u32) -> Result<(), PassStateError>`
- `fn render_pass_draw_indexed_with_id(self: &Self, pass: id::RenderPassEncoderId, index_count: u32, instance_count: u32, first_index: u32, base_vertex: i32, first_instance: u32) -> Result<(), PassStateError>`
- `fn render_pass_draw_mesh_tasks(self: &Self, pass: & mut RenderPass, group_count_x: u32, group_count_y: u32, group_count_z: u32) -> Result<(), RenderPassError>`
- `fn render_pass_draw_indirect(self: &Self, pass: & mut RenderPass, buffer_id: id::BufferId, offset: BufferAddress) -> Result<(), PassStateError>`
- `fn render_pass_draw_indirect_with_id(self: &Self, pass: id::RenderPassEncoderId, buffer_id: id::BufferId, offset: BufferAddress) -> Result<(), PassStateError>`
- `fn render_pass_draw_indexed_indirect(self: &Self, pass: & mut RenderPass, buffer_id: id::BufferId, offset: BufferAddress) -> Result<(), PassStateError>`
- `fn render_pass_draw_indexed_indirect_with_id(self: &Self, pass: id::RenderPassEncoderId, buffer_id: id::BufferId, offset: BufferAddress) -> Result<(), PassStateError>`
- `fn render_pass_draw_mesh_tasks_indirect(self: &Self, pass: & mut RenderPass, buffer_id: id::BufferId, offset: BufferAddress) -> Result<(), RenderPassError>`
- `fn render_pass_multi_draw_indirect(self: &Self, pass: & mut RenderPass, buffer_id: id::BufferId, offset: BufferAddress, count: u32) -> Result<(), PassStateError>`
- `fn render_pass_multi_draw_indexed_indirect(self: &Self, pass: & mut RenderPass, buffer_id: id::BufferId, offset: BufferAddress, count: u32) -> Result<(), PassStateError>`
- `fn render_pass_multi_draw_mesh_tasks_indirect(self: &Self, pass: & mut RenderPass, buffer_id: id::BufferId, offset: BufferAddress, count: u32) -> Result<(), RenderPassError>`
- `fn render_pass_multi_draw_indirect_count(self: &Self, pass: & mut RenderPass, buffer_id: id::BufferId, offset: BufferAddress, count_buffer_id: id::BufferId, count_buffer_offset: BufferAddress, max_count: u32) -> Result<(), PassStateError>`
- `fn render_pass_multi_draw_indexed_indirect_count(self: &Self, pass: & mut RenderPass, buffer_id: id::BufferId, offset: BufferAddress, count_buffer_id: id::BufferId, count_buffer_offset: BufferAddress, max_count: u32) -> Result<(), PassStateError>`
- `fn render_pass_multi_draw_mesh_tasks_indirect_count(self: &Self, pass: & mut RenderPass, buffer_id: id::BufferId, offset: BufferAddress, count_buffer_id: id::BufferId, count_buffer_offset: BufferAddress, max_count: u32) -> Result<(), RenderPassError>`
- `fn render_pass_push_debug_group(self: &Self, pass: & mut RenderPass, label: &str, color: u32) -> Result<(), PassStateError>`
- `fn render_pass_push_debug_group_with_id(self: &Self, pass: id::RenderPassEncoderId, label: &str, color: u32) -> Result<(), PassStateError>`
- `fn render_pass_pop_debug_group(self: &Self, pass: & mut RenderPass) -> Result<(), PassStateError>`
- `fn render_pass_pop_debug_group_with_id(self: &Self, pass: id::RenderPassEncoderId) -> Result<(), PassStateError>`
- `fn render_pass_insert_debug_marker(self: &Self, pass: & mut RenderPass, label: &str, color: u32) -> Result<(), PassStateError>`
- `fn render_pass_insert_debug_marker_with_id(self: &Self, pass: id::RenderPassEncoderId, label: &str, color: u32) -> Result<(), PassStateError>`
- `fn render_pass_write_timestamp(self: &Self, pass: & mut RenderPass, query_set_id: id::QuerySetId, query_index: u32) -> Result<(), PassStateError>`
- `fn render_pass_write_timestamp_with_id(self: &Self, pass: id::RenderPassEncoderId, query_set_id: id::QuerySetId, query_index: u32) -> Result<(), PassStateError>`
- `fn render_pass_begin_occlusion_query(self: &Self, pass: & mut RenderPass, query_index: u32) -> Result<(), PassStateError>`
- `fn render_pass_begin_occlusion_query_with_id(self: &Self, pass: id::RenderPassEncoderId, query_index: u32) -> Result<(), PassStateError>`
- `fn render_pass_end_occlusion_query(self: &Self, pass: & mut RenderPass) -> Result<(), PassStateError>`
- `fn render_pass_end_occlusion_query_with_id(self: &Self, pass: id::RenderPassEncoderId) -> Result<(), PassStateError>`
- `fn render_pass_begin_pipeline_statistics_query(self: &Self, pass: & mut RenderPass, query_set_id: id::QuerySetId, query_index: u32) -> Result<(), PassStateError>`
- `fn render_pass_begin_pipeline_statistics_query_with_id(self: &Self, pass: id::RenderPassEncoderId, query_set_id: id::QuerySetId, query_index: u32) -> Result<(), PassStateError>`
- `fn render_pass_end_pipeline_statistics_query(self: &Self, pass: & mut RenderPass) -> Result<(), PassStateError>`
- `fn render_pass_end_pipeline_statistics_query_with_id(self: &Self, pass: id::RenderPassEncoderId) -> Result<(), PassStateError>`
- `fn render_pass_execute_bundles(self: &Self, pass: & mut RenderPass, render_bundle_ids: &[id::RenderBundleId]) -> Result<(), PassStateError>`
- `fn render_pass_execute_bundles_with_id(self: &Self, pass: id::RenderPassEncoderId, render_bundle_ids: &[id::RenderBundleId]) -> Result<(), PassStateError>`
- `fn render_bundle_encoder_set_bind_group(self: &Self, bundle: & mut RenderBundleEncoder, index: u32, bind_group_id: Option<id::BindGroupId>, offsets: &[wgt::DynamicOffset]) -> Result<(), PassStateError>`
- `fn render_bundle_encoder_set_bind_group_with_id(self: &Self, bundle_encoder: id::RenderBundleEncoderId, index: u32, bind_group_id: Option<id::BindGroupId>, offsets: &[wgt::DynamicOffset]) -> Result<(), PassStateError>`
- `fn render_bundle_encoder_set_pipeline(self: &Self, bundle: & mut RenderBundleEncoder, pipeline_id: id::RenderPipelineId) -> Result<(), PassStateError>`
- `fn render_bundle_encoder_set_pipeline_with_id(self: &Self, bundle_encoder: id::RenderBundleEncoderId, pipeline_id: id::RenderPipelineId) -> Result<(), PassStateError>`
- `fn render_bundle_encoder_set_vertex_buffer(self: &Self, bundle: & mut RenderBundleEncoder, slot: u32, buffer_id: Option<id::BufferId>, offset: wgt::BufferAddress, size: Option<wgt::BufferSize>) -> Result<(), PassStateError>`
- `fn render_bundle_encoder_set_vertex_buffer_with_id(self: &Self, bundle_encoder: id::RenderBundleEncoderId, slot: u32, buffer_id: Option<id::BufferId>, offset: wgt::BufferAddress, size: Option<wgt::BufferSize>) -> Result<(), PassStateError>`
- `fn render_bundle_encoder_set_index_buffer(self: &Self, encoder: & mut RenderBundleEncoder, buffer: id::BufferId, index_format: wgt::IndexFormat, offset: wgt::BufferAddress, size: Option<wgt::BufferSize>) -> Result<(), PassStateError>`
- `fn render_bundle_encoder_set_index_buffer_with_id(self: &Self, bundle_encoder: id::RenderBundleEncoderId, buffer: id::BufferId, index_format: wgt::IndexFormat, offset: wgt::BufferAddress, size: Option<wgt::BufferSize>) -> Result<(), PassStateError>`
- `fn render_bundle_encoder_set_immediates(self: &Self, pass: & mut RenderBundleEncoder, offset: u32, data: &[u8]) -> Result<(), PassStateError>`
- `fn render_bundle_encoder_set_immediates_with_id(self: &Self, bundle_encoder: id::RenderBundleEncoderId, offset: u32, data: &[u8]) -> Result<(), PassStateError>`
- `fn render_bundle_encoder_draw(self: &Self, bundle: & mut RenderBundleEncoder, vertex_count: u32, instance_count: u32, first_vertex: u32, first_instance: u32) -> Result<(), PassStateError>`
- `fn render_bundle_encoder_draw_with_id(self: &Self, bundle_encoder: id::RenderBundleEncoderId, vertex_count: u32, instance_count: u32, first_vertex: u32, first_instance: u32) -> Result<(), PassStateError>`
- `fn render_bundle_encoder_draw_indexed(self: &Self, bundle: & mut RenderBundleEncoder, index_count: u32, instance_count: u32, first_index: u32, base_vertex: i32, first_instance: u32) -> Result<(), PassStateError>`
- `fn render_bundle_encoder_draw_indexed_with_id(self: &Self, bundle_encoder: id::RenderBundleEncoderId, index_count: u32, instance_count: u32, first_index: u32, base_vertex: i32, first_instance: u32) -> Result<(), PassStateError>`
- `fn render_bundle_encoder_draw_indirect(self: &Self, bundle: & mut RenderBundleEncoder, buffer_id: id::BufferId, offset: wgt::BufferAddress) -> Result<(), PassStateError>`
- `fn render_bundle_encoder_draw_indirect_with_id(self: &Self, bundle_encoder: id::RenderBundleEncoderId, buffer_id: id::BufferId, offset: wgt::BufferAddress) -> Result<(), PassStateError>`
- `fn render_bundle_encoder_draw_indexed_indirect(self: &Self, bundle: & mut RenderBundleEncoder, buffer_id: id::BufferId, offset: wgt::BufferAddress) -> Result<(), PassStateError>`
- `fn render_bundle_encoder_draw_indexed_indirect_with_id(self: &Self, bundle_encoder: id::RenderBundleEncoderId, buffer_id: id::BufferId, offset: wgt::BufferAddress) -> Result<(), PassStateError>`
- `fn render_bundle_encoder_push_debug_group(self: &Self, bundle: & mut RenderBundleEncoder, label: &str) -> Result<(), PassStateError>`
- `fn render_bundle_encoder_push_debug_group_with_id(self: &Self, bundle_encoder: id::RenderBundleEncoderId, label: &str) -> Result<(), PassStateError>`
- `fn render_bundle_encoder_pop_debug_group(self: &Self, bundle: & mut RenderBundleEncoder) -> Result<(), PassStateError>`
- `fn render_bundle_encoder_pop_debug_group_with_id(self: &Self, bundle_encoder: id::RenderBundleEncoderId) -> Result<(), PassStateError>`
- `fn render_bundle_encoder_insert_debug_marker(self: &Self, bundle: & mut RenderBundleEncoder, label: &str) -> Result<(), PassStateError>`
- `fn render_bundle_encoder_insert_debug_marker_with_id(self: &Self, bundle_encoder: id::RenderBundleEncoderId, label: &str) -> Result<(), PassStateError>`
- `fn command_encoder_transition_resources<impl Iterator<Item = wgt::BufferTransition<BufferId>>, impl Iterator<Item = wgt::TextureTransition<TextureId>>>(self: &Self, command_encoder_id: CommandEncoderId, buffer_transitions: impl Trait, texture_transitions: impl Trait) -> Result<(), EncoderStateError>`
- `fn command_encoder_clear_buffer(self: &Self, command_encoder_id: CommandEncoderId, dst: BufferId, offset: BufferAddress, size: Option<BufferAddress>) -> Result<(), EncoderStateError>`
- `fn command_encoder_clear_texture(self: &Self, command_encoder_id: CommandEncoderId, dst: TextureId, subresource_range: &ImageSubresourceRange) -> Result<(), EncoderStateError>`
- `fn command_encoder_mark_acceleration_structures_built(self: &Self, command_encoder_id: CommandEncoderId, blas_ids: &[BlasId], tlas_ids: &[TlasId]) -> Result<(), EncoderStateError>`
- `fn command_encoder_build_acceleration_structures<'a, impl Iterator<Item = BlasBuildEntry<'a>>, impl Iterator<Item = TlasPackage<'a>>>(self: &Self, command_encoder_id: CommandEncoderId, blas_iter: impl Trait, tlas_iter: impl Trait) -> Result<(), EncoderStateError>`
- `fn buffer_as_hal<A>(self: &Self, id: BufferId) -> Option<impl Trait>` - # Safety
- `fn texture_as_hal<A>(self: &Self, id: TextureId) -> Option<impl Trait>` - # Safety
- `fn texture_view_as_hal<A>(self: &Self, id: TextureViewId) -> Option<impl Trait>` - # Safety
- `fn adapter_as_hal<A>(self: &Self, id: AdapterId) -> Option<impl Trait>` - # Safety
- `fn device_as_hal<A>(self: &Self, id: DeviceId) -> Option<impl Trait>` - # Safety
- `fn device_fence_as_hal<A>(self: &Self, id: DeviceId) -> Option<impl Trait>` - # Safety
- `fn surface_as_hal<A>(self: &Self, id: SurfaceId) -> Option<impl Trait>` - # Safety
- `fn command_encoder_as_hal_mut<A, F, R>(self: &Self, id: CommandEncoderId, hal_command_encoder_callback: F) -> R` - Encode commands using the raw HAL command encoder.
- `fn queue_as_hal<A>(self: &Self, id: QueueId) -> Option<impl Trait>` - # Safety
- `fn blas_as_hal<A>(self: &Self, id: BlasId) -> Option<impl Trait>` - # Safety
- `fn tlas_as_hal<A>(self: &Self, id: TlasId) -> Option<impl Trait>` - # Safety
- `fn new(name: &str, instance_desc: wgt::InstanceDescriptor, telemetry: Option<hal::Telemetry>) -> Self`
- `fn from_hal_instance<A>(name: &str, hal_instance: <A as >::Instance) -> Self` - # Safety
- `fn instance_as_hal<A>(self: &Self) -> Option<&<A as >::Instance>` - # Safety
- `fn from_instance(instance: Instance) -> Self` - # Safety
- `fn generate_report(self: &Self) -> GlobalReport`
- `fn compute_pass_set_bind_group(self: &Self, pass: & mut ComputePass, index: u32, bind_group_id: Option<id::BindGroupId>, offsets: &[DynamicOffset]) -> Result<(), PassStateError>`
- `fn compute_pass_set_bind_group_with_id(self: &Self, pass_id: id::ComputePassEncoderId, index: u32, bind_group_id: Option<id::BindGroupId>, offsets: &[DynamicOffset]) -> Result<(), PassStateError>`
- `fn compute_pass_set_pipeline(self: &Self, pass: & mut ComputePass, pipeline_id: id::ComputePipelineId) -> Result<(), PassStateError>`
- `fn compute_pass_set_pipeline_with_id(self: &Self, pass_id: id::ComputePassEncoderId, pipeline_id: id::ComputePipelineId) -> Result<(), PassStateError>`
- `fn compute_pass_set_immediates(self: &Self, pass: & mut ComputePass, offset: u32, data: &[u8]) -> Result<(), PassStateError>`
- `fn compute_pass_set_immediates_with_id(self: &Self, pass_id: id::ComputePassEncoderId, offset: u32, data: &[u8]) -> Result<(), PassStateError>`
- `fn compute_pass_dispatch_workgroups(self: &Self, pass: & mut ComputePass, groups_x: u32, groups_y: u32, groups_z: u32) -> Result<(), PassStateError>`
- `fn compute_pass_dispatch_workgroups_with_id(self: &Self, pass_id: id::ComputePassEncoderId, groups_x: u32, groups_y: u32, groups_z: u32) -> Result<(), PassStateError>`
- `fn compute_pass_dispatch_workgroups_indirect(self: &Self, pass: & mut ComputePass, buffer_id: id::BufferId, offset: BufferAddress) -> Result<(), PassStateError>`
- `fn compute_pass_dispatch_workgroups_indirect_with_id(self: &Self, pass_id: id::ComputePassEncoderId, buffer_id: id::BufferId, offset: BufferAddress) -> Result<(), PassStateError>`
- `fn compute_pass_push_debug_group(self: &Self, pass: & mut ComputePass, label: &str, color: u32) -> Result<(), PassStateError>`
- `fn compute_pass_push_debug_group_with_id(self: &Self, pass_id: id::ComputePassEncoderId, label: &str, color: u32) -> Result<(), PassStateError>`
- `fn compute_pass_pop_debug_group(self: &Self, pass: & mut ComputePass) -> Result<(), PassStateError>`
- `fn compute_pass_pop_debug_group_with_id(self: &Self, pass_id: id::ComputePassEncoderId) -> Result<(), PassStateError>`
- `fn compute_pass_insert_debug_marker(self: &Self, pass: & mut ComputePass, label: &str, color: u32) -> Result<(), PassStateError>`
- `fn compute_pass_insert_debug_marker_with_id(self: &Self, pass_id: id::ComputePassEncoderId, label: &str, color: u32) -> Result<(), PassStateError>`
- `fn compute_pass_write_timestamp(self: &Self, pass: & mut ComputePass, query_set_id: id::QuerySetId, query_index: u32) -> Result<(), PassStateError>`
- `fn compute_pass_write_timestamp_with_id(self: &Self, pass_id: id::ComputePassEncoderId, query_set_id: id::QuerySetId, query_index: u32) -> Result<(), PassStateError>`
- `fn compute_pass_begin_pipeline_statistics_query(self: &Self, pass: & mut ComputePass, query_set_id: id::QuerySetId, query_index: u32) -> Result<(), PassStateError>`
- `fn compute_pass_begin_pipeline_statistics_query_with_id(self: &Self, pass_id: id::ComputePassEncoderId, query_set_id: id::QuerySetId, query_index: u32) -> Result<(), PassStateError>`
- `fn compute_pass_end_pipeline_statistics_query(self: &Self, pass: & mut ComputePass) -> Result<(), PassStateError>`
- `fn compute_pass_end_pipeline_statistics_query_with_id(self: &Self, pass_id: id::ComputePassEncoderId) -> Result<(), PassStateError>`
- `fn compute_pass_transition_resources<impl Iterator<Item = wgt::BufferTransition<id::BufferId>>, impl Iterator<Item = wgt::TextureTransition<id::TextureViewId>>>(self: &Self, pass: & mut ComputePass, buffer_transitions: impl Trait, texture_transitions: impl Trait) -> Result<(), PassStateError>`
- `fn command_encoder_write_timestamp(self: &Self, command_encoder_id: id::CommandEncoderId, query_set_id: id::QuerySetId, query_index: u32) -> Result<(), EncoderStateError>`
- `fn command_encoder_resolve_query_set(self: &Self, command_encoder_id: id::CommandEncoderId, query_set_id: id::QuerySetId, start_query: u32, query_count: u32, destination: id::BufferId, destination_offset: BufferAddress) -> Result<(), EncoderStateError>`
- `fn command_encoder_finish(self: &Self, encoder_id: id::CommandEncoderId, desc: &wgt::CommandBufferDescriptor<Label>, id_in: Option<id::CommandBufferId>) -> (id::CommandBufferId, Option<(String, CommandEncoderError)>)` - Finishes a command encoder, creating a command buffer and returning errors that were
- `fn command_encoder_push_debug_group(self: &Self, encoder_id: id::CommandEncoderId, label: &str) -> Result<(), EncoderStateError>`
- `fn command_encoder_insert_debug_marker(self: &Self, encoder_id: id::CommandEncoderId, label: &str) -> Result<(), EncoderStateError>`
- `fn command_encoder_pop_debug_group(self: &Self, encoder_id: id::CommandEncoderId) -> Result<(), EncoderStateError>`
- `fn device_create_blas(self: &Self, device_id: id::DeviceId, desc: &resource::BlasDescriptor, sizes: wgt::BlasGeometrySizeDescriptors, id_in: Option<BlasId>) -> (BlasId, Option<u64>, Option<CreateBlasError>)`
- `fn device_create_tlas(self: &Self, device_id: id::DeviceId, desc: &resource::TlasDescriptor, id_in: Option<TlasId>) -> (TlasId, Option<CreateTlasError>)`
- `fn blas_drop(self: &Self, blas_id: BlasId)`
- `fn tlas_drop(self: &Self, tlas_id: TlasId)`
- `fn blas_prepare_compact_async(self: &Self, blas_id: BlasId, callback: Option<BlasCompactCallback>) -> Result<crate::SubmissionIndex, BlasPrepareCompactError>`
- `fn ready_for_compaction(self: &Self, blas_id: BlasId) -> Result<bool, InvalidResourceError>`
- `fn instance_create_surface(self: &Self, display_handle: Option<raw_window_handle::RawDisplayHandle>, window_handle: raw_window_handle::RawWindowHandle, id_in: Option<SurfaceId>) -> Result<SurfaceId, CreateSurfaceError>` - Creates a new surface targeting the given display/window handles.
- `fn instance_create_surface_from_visual(self: &Self, visual: *mut core::ffi::c_void, id_in: Option<SurfaceId>) -> Result<SurfaceId, CreateSurfaceError>` - # Safety
- `fn instance_create_surface_from_surface_handle(self: &Self, surface_handle: *mut core::ffi::c_void, id_in: Option<SurfaceId>) -> Result<SurfaceId, CreateSurfaceError>` - # Safety
- `fn instance_create_surface_from_swap_chain_panel(self: &Self, swap_chain_panel: *mut core::ffi::c_void, id_in: Option<SurfaceId>) -> Result<SurfaceId, CreateSurfaceError>` - # Safety
- `fn surface_drop(self: &Self, id: SurfaceId)`
- `fn enumerate_adapters(self: &Self, backends: Backends, apply_limit_buckets: bool) -> Vec<AdapterId>`
- `fn request_adapter(self: &Self, desc: &RequestAdapterOptions, backends: Backends, id_in: Option<AdapterId>) -> Result<AdapterId, wgt::RequestAdapterError>`
- `fn create_adapter_from_hal(self: &Self, hal_adapter: hal::DynExposedAdapter, input: Option<AdapterId>) -> AdapterId` - Create an adapter from a HAL adapter.
- `fn adapter_get_info(self: &Self, adapter_id: AdapterId) -> wgt::AdapterInfo`
- `fn adapter_get_texture_format_features(self: &Self, adapter_id: AdapterId, format: wgt::TextureFormat) -> wgt::TextureFormatFeatures`
- `fn adapter_features(self: &Self, adapter_id: AdapterId) -> wgt::Features`
- `fn adapter_limits(self: &Self, adapter_id: AdapterId) -> wgt::Limits`
- `fn adapter_downlevel_capabilities(self: &Self, adapter_id: AdapterId) -> wgt::DownlevelCapabilities`
- `fn adapter_get_presentation_timestamp(self: &Self, adapter_id: AdapterId) -> wgt::PresentationTimestamp`
- `fn adapter_cooperative_matrix_properties(self: &Self, adapter_id: AdapterId) -> Vec<wgt::CooperativeMatrixProperties>`
- `fn adapter_drop(self: &Self, adapter_id: AdapterId)`
- `fn command_encoder_begin_render_pass(self: &Self, encoder_id: id::CommandEncoderId, desc: &RenderPassDescriptor) -> (RenderPass, Option<CommandEncoderError>)` - Creates a render pass.
- `fn command_encoder_begin_render_pass_with_id(self: &Self, encoder_id: id::CommandEncoderId, desc: &RenderPassDescriptor, id_in: Option<id::RenderPassEncoderId>) -> (id::RenderPassEncoderId, Option<CommandEncoderError>)`
- `fn render_pass_end(self: &Self, pass: & mut RenderPass) -> Result<(), EncoderStateError>`
- `fn render_pass_end_with_id(self: &Self, pass: id::RenderPassEncoderId) -> Result<(), EncoderStateError>`
- `fn render_pass_drop(self: &Self, pass: id::RenderPassEncoderId)`
- `fn command_encoder_copy_buffer_to_buffer(self: &Self, command_encoder_id: CommandEncoderId, source: BufferId, source_offset: BufferAddress, destination: BufferId, destination_offset: BufferAddress, size: Option<BufferAddress>) -> Result<(), EncoderStateError>`
- `fn command_encoder_copy_buffer_to_texture(self: &Self, command_encoder_id: CommandEncoderId, source: &wgt::TexelCopyBufferInfo<crate::BufferId>, destination: &wgt::TexelCopyTextureInfo<TextureId>, copy_size: &Extent3d) -> Result<(), EncoderStateError>`
- `fn command_encoder_copy_texture_to_buffer(self: &Self, command_encoder_id: CommandEncoderId, source: &wgt::TexelCopyTextureInfo<TextureId>, destination: &wgt::TexelCopyBufferInfo<crate::BufferId>, copy_size: &Extent3d) -> Result<(), EncoderStateError>`
- `fn command_encoder_copy_texture_to_texture(self: &Self, command_encoder_id: CommandEncoderId, source: &wgt::TexelCopyTextureInfo<TextureId>, destination: &wgt::TexelCopyTextureInfo<TextureId>, copy_size: &Extent3d) -> Result<(), EncoderStateError>`
- `fn queue_write_buffer(self: &Self, queue_id: QueueId, buffer_id: id::BufferId, buffer_offset: wgt::BufferAddress, data: &[u8]) -> Result<(), QueueWriteError>`
- `fn queue_create_staging_buffer(self: &Self, queue_id: QueueId, buffer_size: wgt::BufferSize, id_in: Option<id::StagingBufferId>) -> Result<(id::StagingBufferId, NonNull<u8>), QueueWriteError>`
- `fn queue_write_staging_buffer(self: &Self, queue_id: QueueId, buffer_id: id::BufferId, buffer_offset: wgt::BufferAddress, staging_buffer_id: id::StagingBufferId) -> Result<(), QueueWriteError>`
- `fn queue_validate_write_buffer(self: &Self, queue_id: QueueId, buffer_id: id::BufferId, buffer_offset: u64, buffer_size: wgt::BufferSize) -> Result<(), QueueWriteError>`
- `fn queue_write_texture(self: &Self, queue_id: QueueId, destination: &wgt::TexelCopyTextureInfo<id::TextureId>, data: &[u8], data_layout: &wgt::TexelCopyBufferLayout, size: &wgt::Extent3d) -> Result<(), QueueWriteError>`
- `fn queue_submit(self: &Self, queue_id: QueueId, command_buffer_ids: &[id::CommandBufferId]) -> Result<SubmissionIndex, (SubmissionIndex, QueueSubmitError)>`
- `fn queue_get_timestamp_period(self: &Self, queue_id: QueueId) -> f32`
- `fn queue_on_submitted_work_done(self: &Self, queue_id: QueueId, closure: SubmittedWorkDoneClosure) -> SubmissionIndex`
- `fn queue_compact_blas(self: &Self, queue_id: QueueId, blas_id: BlasId, id_in: Option<BlasId>) -> (BlasId, Option<u64>, Option<CompactBlasError>)`

**Traits:** Send, Sync

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## wgpu_core::global::GlobalReport

*Struct*

**Fields:**
- `surfaces: crate::RegistryReport`
- `hub: crate::HubReport`

**Methods:**

- `fn surfaces(self: &Self) -> &RegistryReport`
- `fn hub_report(self: &Self) -> &HubReport`

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



