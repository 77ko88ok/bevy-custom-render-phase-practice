# bevy_render

# Useful Environment Variables

Both `bevy_render` and `wgpu` have a number of environment variable options for changing the runtime behavior
of both crates. Many of these may be useful in development or release environments.

- `WGPU_DEBUG=1` enables debug labels, which can be useful in release builds.
- `WGPU_VALIDATION=0` disables validation layers. This can help with particularly spammy errors.
- `WGPU_FORCE_FALLBACK_ADAPTER=1` attempts to force software rendering. This typically matches what is used in CI.
- `WGPU_ADAPTER_NAME` allows selecting a specific adapter by name.
- `WGPU_SETTINGS_PRIO=webgl2` uses webgl2 limits.
- `WGPU_SETTINGS_PRIO=webgpu` uses webgpu limits.
- `VERBOSE_SHADER_ERROR=1` prints more detailed information about WGSL compilation errors, such as shader defs and shader entrypoint.

## Modules

### [`bevy_render`](bevy_render.md)

*1 enum, 1 macro, 1 trait, 29 modules, 5 functions, 6 structs*

### [`batching`](batching.md)

*1 function, 1 struct, 2 modules, 2 traits*

### [`batching::gpu_preprocessing`](batching/gpu_preprocessing.md)

*14 functions, 2 enums, 2 traits, 34 structs*

### [`batching::gpu_preprocessing::InstanceInputUniformBuffer`](batching/gpu_preprocessing/InstanceInputUniformBuffer.md)

*1 function*

### [`batching::gpu_preprocessing::PreviousInstanceInputUniformBuffer`](batching/gpu_preprocessing/PreviousInstanceInputUniformBuffer.md)

*2 functions*

### [`batching::no_gpu_preprocessing`](batching/no_gpu_preprocessing.md)

*1 struct, 4 functions*

### [`camera`](camera.md)

*1 trait, 12 structs, 2 enums, 7 functions*

### [`combined_bind_group`](combined_bind_group.md)

*1 struct, 7 functions*

### [`diagnostic`](diagnostic.md)

*1 trait, 2 functions, 3 structs*

### [`diagnostic::PassSpanGuard`](diagnostic/PassSpanGuard.md)

*1 function*

### [`diagnostic::TimeSpanGuard`](diagnostic/TimeSpanGuard.md)

*1 function*

### [`diagnostic::erased_render_asset_diagnostic_plugin`](diagnostic/erased_render_asset_diagnostic_plugin.md)

*1 struct*

### [`diagnostic::internal`](diagnostic/internal.md)

*1 enum, 2 structs, 3 traits*

### [`diagnostic::internal::DiagnosticsRecorder`](diagnostic/internal/DiagnosticsRecorder.md)

*2 functions*

### [`diagnostic::mesh_allocator_diagnostic_plugin`](diagnostic/mesh_allocator_diagnostic_plugin.md)

*1 struct*

### [`diagnostic::render_asset_diagnostic_plugin`](diagnostic/render_asset_diagnostic_plugin.md)

*1 struct*

### [`erased_render_asset`](erased_render_asset.md)

*1 enum, 1 function, 2 traits, 5 structs*

### [`error_handler`](error_handler.md)

*1 enum, 3 structs*

### [`extract_component`](extract_component.md)

*1 type alias*

### [`extract_resource`](extract_resource.md)

*1 type alias*

### [`globals`](globals.md)

*3 structs*

### [`gpu_component_array_buffer`](gpu_component_array_buffer.md)

*1 trait, 2 structs*

### [`gpu_readback`](gpu_readback.md)

*2 enums, 3 structs*

### [`material_bind_groups`](material_bind_groups.md)

*1 enum, 12 structs, 3 functions*

### [`material_bind_groups::MaterialBindGroupAllocator`](material_bind_groups/MaterialBindGroupAllocator.md)

*4 functions*

### [`mesh`](mesh.md)

*1 enum, 1 function, 2 modules, 5 structs*

### [`mesh::allocator`](mesh/allocator.md)

*1 enum, 1 function, 2 type aliases, 7 structs*

### [`mesh::morph`](mesh/morph.md)

*1 struct, 2 enums*

### [`occlusion_culling`](occlusion_culling.md)

*4 structs*

### [`pipelined_rendering`](pipelined_rendering.md)

*3 structs*

### [`render_asset`](render_asset.md)

*2 enums, 2 traits, 3 functions, 7 structs*

### [`render_phase`](render_phase.md)

*1 constant, 1 function, 19 structs, 3 enums, 5 traits*

### [`render_phase::draw`](render_phase/draw.md)

*2 enums, 3 structs, 3 traits*

### [`render_phase::draw::DrawFunctions`](render_phase/draw/DrawFunctions.md)

*2 functions*

### [`render_phase::draw::DrawFunctionsInternal`](render_phase/draw/DrawFunctionsInternal.md)

*1 function*

### [`render_phase::draw_state`](render_phase/draw_state.md)

*1 struct*

### [`render_phase::draw_state::TrackedRenderPass`](render_phase/draw_state/TrackedRenderPass.md)

*6 functions*

### [`render_phase::rangefinder`](render_phase/rangefinder.md)

*1 struct*

### [`render_resource`](render_resource.md)

*1 module*

### [`render_resource::atomic_pod`](render_resource/atomic_pod.md)

*2 structs, 2 traits*

### [`render_resource::batched_uniform_buffer`](render_resource/batched_uniform_buffer.md)

*1 struct*

### [`render_resource::bind_group`](render_resource/bind_group.md)

*2 traits, 3 enums, 7 structs*

### [`render_resource::bind_group_entries`](render_resource/bind_group_entries.md)

*2 structs, 3 traits*

### [`render_resource::bind_group_layout`](render_resource/bind_group_layout.md)

*2 structs*

### [`render_resource::bindless`](render_resource/bindless.md)

*1 constant, 1 function, 1 static, 2 enums, 5 structs*

### [`render_resource::bindless::BindlessResourceType`](render_resource/bindless/BindlessResourceType.md)

*1 function*

### [`render_resource::buffer`](render_resource/buffer.md)

*3 structs*

### [`render_resource::buffer_vec`](render_resource/buffer_vec.md)

*1 enum, 5 structs*

### [`render_resource::buffer_vec::AtomicRawBufferVec`](render_resource/buffer_vec/AtomicRawBufferVec.md)

*2 functions*

### [`render_resource::buffer_vec::BufferVec`](render_resource/buffer_vec/BufferVec.md)

*3 functions*

### [`render_resource::buffer_vec::PartialBufferVec`](render_resource/buffer_vec/PartialBufferVec.md)

*4 functions*

### [`render_resource::buffer_vec::RawBufferVec`](render_resource/buffer_vec/RawBufferVec.md)

*4 functions*

### [`render_resource::buffer_vec::UninitBufferVec`](render_resource/buffer_vec/UninitBufferVec.md)

*1 function*

### [`render_resource::gpu_array_buffer`](render_resource/gpu_array_buffer.md)

*1 enum, 1 struct, 1 trait*

### [`render_resource::pipeline`](render_resource/pipeline.md)

*4 structs*

### [`render_resource::pipeline_cache`](render_resource/pipeline_cache.md)

*2 enums, 2 structs*

### [`render_resource::pipeline_cache::PipelineCache`](render_resource/pipeline_cache/PipelineCache.md)

*8 functions*

### [`render_resource::pipeline_specializer`](render_resource/pipeline_specializer.md)

*3 structs, 3 traits*

### [`render_resource::sparse_buffer_vec`](render_resource/sparse_buffer_vec.md)

*1 type alias, 3 functions, 8 structs*

### [`render_resource::sparse_buffer_vec::AtomicSparseBufferVec`](render_resource/sparse_buffer_vec/AtomicSparseBufferVec.md)

*3 functions*

### [`render_resource::specializer`](render_resource/specializer.md)

*1 struct, 1 type alias, 3 traits*

### [`render_resource::storage_buffer`](render_resource/storage_buffer.md)

*2 structs*

### [`render_resource::storage_buffer::DynamicStorageBuffer`](render_resource/storage_buffer/DynamicStorageBuffer.md)

*2 functions*

### [`render_resource::storage_buffer::StorageBuffer`](render_resource/storage_buffer/StorageBuffer.md)

*1 function*

### [`render_resource::texture`](render_resource/texture.md)

*9 structs*

### [`render_resource::uniform_buffer`](render_resource/uniform_buffer.md)

*3 structs*

### [`render_resource::uniform_buffer::DynamicUniformBuffer`](render_resource/uniform_buffer/DynamicUniformBuffer.md)

*3 functions*

### [`render_resource::uniform_buffer::UniformBuffer`](render_resource/uniform_buffer/UniformBuffer.md)

*1 function*

### [`renderer`](renderer.md)

*1 enum, 2 functions, 5 structs*

### [`renderer::render_context`](renderer/render_context.md)

*7 structs*

### [`renderer::render_context::RenderContext`](renderer/render_context/RenderContext.md)

*1 function*

### [`renderer::render_device`](renderer/render_device.md)

*1 struct*

### [`renderer::render_device::RenderDevice`](renderer/render_device/RenderDevice.md)

*8 functions*

### [`settings`](settings.md)

*1 function, 2 enums, 2 structs*

### [`slab_allocator`](slab_allocator.md)

*1 enum, 2 traits, 9 structs*

### [`slab_allocator::AllocationStage`](slab_allocator/AllocationStage.md)

*2 functions*

### [`slab_allocator::DeallocationStage`](slab_allocator/DeallocationStage.md)

*2 functions*

### [`slab_allocator::SlabAllocator`](slab_allocator/SlabAllocator.md)

*5 functions*

### [`storage`](storage.md)

*1 enum, 4 structs*

### [`sync_component`](sync_component.md)

*1 type alias*

### [`sync_world`](sync_world.md)

*3 type aliases*

### [`texture`](texture.md)

*1 struct*

### [`texture::fallback_image`](texture/fallback_image.md)

*5 structs*

### [`texture::gpu_image`](texture/gpu_image.md)

*1 struct*

### [`texture::manual_texture_view`](texture/manual_texture_view.md)

*2 structs*

### [`texture::texture_attachment`](texture/texture_attachment.md)

*1 enum, 4 structs*

### [`texture::texture_cache`](texture/texture_cache.md)

*1 function, 2 structs*

### [`uniform`](uniform.md)

*3 structs*

### [`view`](view.md)

*1 constant, 1 trait, 18 structs, 3 enums, 3 modules, 7 functions*

### [`view::ViewTarget`](view/ViewTarget.md)

*3 functions*

### [`view::composition`](view/composition.md)

*2 functions, 2 structs*

### [`view::visibility`](view/visibility.md)

*1 function, 1 type alias, 7 structs*

### [`view::visibility::RenderVisibleEntitiesClass`](view/visibility/RenderVisibleEntitiesClass.md)

*1 function*

### [`view::visibility::range`](view/visibility/range.md)

*1 constant, 2 functions, 2 structs*

### [`view::window`](view/window.md)

*1 module, 3 functions, 3 structs*

### [`view::window::screenshot`](view/window/screenshot.md)

*3 functions, 7 structs*

