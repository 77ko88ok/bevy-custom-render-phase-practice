**ash > device**

# Module: device

## Contents

**Structs**

- [`Device`](#device) - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/VkDevice.html>

---

## ash::device::Device

*Struct*

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/VkDevice.html>

**Methods:**

- `fn fp_v1_0(self: &Self) -> &crate::DeviceFnV1_0`
- `fn destroy_device(self: &Self, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyDevice.html>
- `fn destroy_sampler(self: &Self, sampler: vk::Sampler, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroySampler.html>
- `fn free_memory(self: &Self, memory: vk::DeviceMemory, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkFreeMemory.html>
- `fn free_command_buffers(self: &Self, command_pool: vk::CommandPool, command_buffers: &[vk::CommandBuffer])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkFreeCommandBuffers.html>
- `fn create_event(self: &Self, create_info: &vk::EventCreateInfo, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::Event>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateEvent.html>
- `fn get_event_status(self: &Self, event: vk::Event) -> VkResult<bool>` - Returns [`true`] if the event was set, and [`false`] if the event was reset, otherwise it will
- `fn set_event(self: &Self, event: vk::Event) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkSetEvent.html>
- `fn reset_event(self: &Self, event: vk::Event) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkResetEvent.html>
- `fn cmd_set_event(self: &Self, command_buffer: vk::CommandBuffer, event: vk::Event, stage_mask: vk::PipelineStageFlags)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetEvent.html>
- `fn cmd_reset_event(self: &Self, command_buffer: vk::CommandBuffer, event: vk::Event, stage_mask: vk::PipelineStageFlags)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdResetEvent.html>
- `fn cmd_wait_events(self: &Self, command_buffer: vk::CommandBuffer, events: &[vk::Event], src_stage_mask: vk::PipelineStageFlags, dst_stage_mask: vk::PipelineStageFlags, memory_barriers: &[vk::MemoryBarrier], buffer_memory_barriers: &[vk::BufferMemoryBarrier], image_memory_barriers: &[vk::ImageMemoryBarrier])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdWaitEvents.html>
- `fn destroy_fence(self: &Self, fence: vk::Fence, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyFence.html>
- `fn destroy_event(self: &Self, event: vk::Event, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyEvent.html>
- `fn destroy_image(self: &Self, image: vk::Image, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyImage.html>
- `fn destroy_command_pool(self: &Self, pool: vk::CommandPool, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyCommandPool.html>
- `fn destroy_image_view(self: &Self, image_view: vk::ImageView, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyImageView.html>
- `fn destroy_render_pass(self: &Self, renderpass: vk::RenderPass, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyRenderPass.html>
- `fn destroy_framebuffer(self: &Self, framebuffer: vk::Framebuffer, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyFramebuffer.html>
- `fn destroy_pipeline_layout(self: &Self, pipeline_layout: vk::PipelineLayout, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyPipelineLayout.html>
- `fn destroy_pipeline_cache(self: &Self, pipeline_cache: vk::PipelineCache, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyPipelineCache.html>
- `fn destroy_buffer(self: &Self, buffer: vk::Buffer, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyBuffer.html>
- `fn destroy_shader_module(self: &Self, shader: vk::ShaderModule, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyShaderModule.html>
- `fn destroy_pipeline(self: &Self, pipeline: vk::Pipeline, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyPipeline.html>
- `fn destroy_semaphore(self: &Self, semaphore: vk::Semaphore, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroySemaphore.html>
- `fn destroy_descriptor_pool(self: &Self, pool: vk::DescriptorPool, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyDescriptorPool.html>
- `fn destroy_query_pool(self: &Self, pool: vk::QueryPool, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyQueryPool.html>
- `fn destroy_descriptor_set_layout(self: &Self, layout: vk::DescriptorSetLayout, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyDescriptorSetLayout.html>
- `fn free_descriptor_sets(self: &Self, pool: vk::DescriptorPool, descriptor_sets: &[vk::DescriptorSet]) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkFreeDescriptorSets.html>
- `fn update_descriptor_sets(self: &Self, descriptor_writes: &[vk::WriteDescriptorSet], descriptor_copies: &[vk::CopyDescriptorSet])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkUpdateDescriptorSets.html>
- `fn create_sampler(self: &Self, create_info: &vk::SamplerCreateInfo, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::Sampler>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateSampler.html>
- `fn cmd_blit_image(self: &Self, command_buffer: vk::CommandBuffer, src_image: vk::Image, src_image_layout: vk::ImageLayout, dst_image: vk::Image, dst_image_layout: vk::ImageLayout, regions: &[vk::ImageBlit], filter: vk::Filter)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdBlitImage.html>
- `fn cmd_resolve_image(self: &Self, command_buffer: vk::CommandBuffer, src_image: vk::Image, src_image_layout: vk::ImageLayout, dst_image: vk::Image, dst_image_layout: vk::ImageLayout, regions: &[vk::ImageResolve])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdResolveImage.html>
- `fn cmd_fill_buffer(self: &Self, command_buffer: vk::CommandBuffer, buffer: vk::Buffer, offset: vk::DeviceSize, size: vk::DeviceSize, data: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdFillBuffer.html>
- `fn cmd_update_buffer(self: &Self, command_buffer: vk::CommandBuffer, buffer: vk::Buffer, offset: vk::DeviceSize, data: &[u8])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdUpdateBuffer.html>
- `fn cmd_copy_buffer(self: &Self, command_buffer: vk::CommandBuffer, src_buffer: vk::Buffer, dst_buffer: vk::Buffer, regions: &[vk::BufferCopy])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdCopyBuffer.html>
- `fn cmd_copy_image_to_buffer(self: &Self, command_buffer: vk::CommandBuffer, src_image: vk::Image, src_image_layout: vk::ImageLayout, dst_buffer: vk::Buffer, regions: &[vk::BufferImageCopy])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdCopyImageToBuffer.html>
- `fn cmd_copy_buffer_to_image(self: &Self, command_buffer: vk::CommandBuffer, src_buffer: vk::Buffer, dst_image: vk::Image, dst_image_layout: vk::ImageLayout, regions: &[vk::BufferImageCopy])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdCopyBufferToImage.html>
- `fn cmd_copy_image(self: &Self, command_buffer: vk::CommandBuffer, src_image: vk::Image, src_image_layout: vk::ImageLayout, dst_image: vk::Image, dst_image_layout: vk::ImageLayout, regions: &[vk::ImageCopy])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdCopyImage.html>
- `fn allocate_descriptor_sets(self: &Self, allocate_info: &vk::DescriptorSetAllocateInfo) -> VkResult<Vec<vk::DescriptorSet>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkAllocateDescriptorSets.html>
- `fn create_descriptor_set_layout(self: &Self, create_info: &vk::DescriptorSetLayoutCreateInfo, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::DescriptorSetLayout>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateDescriptorSetLayout.html>
- `fn device_wait_idle(self: &Self) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDeviceWaitIdle.html>
- `fn create_descriptor_pool(self: &Self, create_info: &vk::DescriptorPoolCreateInfo, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::DescriptorPool>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateDescriptorPool.html>
- `fn reset_descriptor_pool(self: &Self, pool: vk::DescriptorPool, flags: vk::DescriptorPoolResetFlags) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkResetDescriptorPool.html>
- `fn reset_command_pool(self: &Self, command_pool: vk::CommandPool, flags: vk::CommandPoolResetFlags) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkResetCommandPool.html>
- `fn reset_command_buffer(self: &Self, command_buffer: vk::CommandBuffer, flags: vk::CommandBufferResetFlags) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkResetCommandBuffer.html>
- `fn reset_fences(self: &Self, fences: &[vk::Fence]) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkResetFences.html>
- `fn cmd_bind_index_buffer(self: &Self, command_buffer: vk::CommandBuffer, buffer: vk::Buffer, offset: vk::DeviceSize, index_type: vk::IndexType)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdBindIndexBuffer.html>
- `fn cmd_clear_color_image(self: &Self, command_buffer: vk::CommandBuffer, image: vk::Image, image_layout: vk::ImageLayout, clear_color_value: &vk::ClearColorValue, ranges: &[vk::ImageSubresourceRange])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdClearColorImage.html>
- `fn cmd_clear_depth_stencil_image(self: &Self, command_buffer: vk::CommandBuffer, image: vk::Image, image_layout: vk::ImageLayout, clear_depth_stencil_value: &vk::ClearDepthStencilValue, ranges: &[vk::ImageSubresourceRange])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdClearDepthStencilImage.html>
- `fn cmd_clear_attachments(self: &Self, command_buffer: vk::CommandBuffer, attachments: &[vk::ClearAttachment], rects: &[vk::ClearRect])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdClearAttachments.html>
- `fn cmd_draw_indexed(self: &Self, command_buffer: vk::CommandBuffer, index_count: u32, instance_count: u32, first_index: u32, vertex_offset: i32, first_instance: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdDrawIndexed.html>
- `fn cmd_draw_indexed_indirect(self: &Self, command_buffer: vk::CommandBuffer, buffer: vk::Buffer, offset: vk::DeviceSize, draw_count: u32, stride: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdDrawIndexedIndirect.html>
- `fn cmd_execute_commands(self: &Self, primary_command_buffer: vk::CommandBuffer, secondary_command_buffers: &[vk::CommandBuffer])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdExecuteCommands.html>
- `fn cmd_bind_descriptor_sets(self: &Self, command_buffer: vk::CommandBuffer, pipeline_bind_point: vk::PipelineBindPoint, layout: vk::PipelineLayout, first_set: u32, descriptor_sets: &[vk::DescriptorSet], dynamic_offsets: &[u32])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdBindDescriptorSets.html>
- `fn cmd_copy_query_pool_results(self: &Self, command_buffer: vk::CommandBuffer, query_pool: vk::QueryPool, first_query: u32, query_count: u32, dst_buffer: vk::Buffer, dst_offset: vk::DeviceSize, stride: vk::DeviceSize, flags: vk::QueryResultFlags)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdCopyQueryPoolResults.html>
- `fn cmd_push_constants(self: &Self, command_buffer: vk::CommandBuffer, layout: vk::PipelineLayout, stage_flags: vk::ShaderStageFlags, offset: u32, constants: &[u8])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdPushConstants.html>
- `fn cmd_begin_render_pass(self: &Self, command_buffer: vk::CommandBuffer, render_pass_begin: &vk::RenderPassBeginInfo, contents: vk::SubpassContents)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdBeginRenderPass.html>
- `fn cmd_next_subpass(self: &Self, command_buffer: vk::CommandBuffer, contents: vk::SubpassContents)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdNextSubpass.html>
- `fn cmd_bind_pipeline(self: &Self, command_buffer: vk::CommandBuffer, pipeline_bind_point: vk::PipelineBindPoint, pipeline: vk::Pipeline)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdBindPipeline.html>
- `fn cmd_set_scissor(self: &Self, command_buffer: vk::CommandBuffer, first_scissor: u32, scissors: &[vk::Rect2D])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetScissor.html>
- `fn cmd_set_line_width(self: &Self, command_buffer: vk::CommandBuffer, line_width: f32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetLineWidth.html>
- `fn cmd_bind_vertex_buffers(self: &Self, command_buffer: vk::CommandBuffer, first_binding: u32, buffers: &[vk::Buffer], offsets: &[vk::DeviceSize])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdBindVertexBuffers.html>
- `fn cmd_end_render_pass(self: &Self, command_buffer: vk::CommandBuffer)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdEndRenderPass.html>
- `fn cmd_draw(self: &Self, command_buffer: vk::CommandBuffer, vertex_count: u32, instance_count: u32, first_vertex: u32, first_instance: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdDraw.html>
- `fn cmd_draw_indirect(self: &Self, command_buffer: vk::CommandBuffer, buffer: vk::Buffer, offset: vk::DeviceSize, draw_count: u32, stride: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdDrawIndirect.html>
- `fn cmd_dispatch(self: &Self, command_buffer: vk::CommandBuffer, group_count_x: u32, group_count_y: u32, group_count_z: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdDispatch.html>
- `fn cmd_dispatch_indirect(self: &Self, command_buffer: vk::CommandBuffer, buffer: vk::Buffer, offset: vk::DeviceSize)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdDispatchIndirect.html>
- `fn cmd_set_viewport(self: &Self, command_buffer: vk::CommandBuffer, first_viewport: u32, viewports: &[vk::Viewport])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetViewport.html>
- `fn cmd_set_depth_bias(self: &Self, command_buffer: vk::CommandBuffer, constant_factor: f32, clamp: f32, slope_factor: f32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetDepthBias.html>
- `fn cmd_set_blend_constants(self: &Self, command_buffer: vk::CommandBuffer, blend_constants: &[f32; 4])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetBlendConstants.html>
- `fn cmd_set_depth_bounds(self: &Self, command_buffer: vk::CommandBuffer, min_depth_bounds: f32, max_depth_bounds: f32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetDepthBounds.html>
- `fn cmd_set_stencil_compare_mask(self: &Self, command_buffer: vk::CommandBuffer, face_mask: vk::StencilFaceFlags, compare_mask: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetStencilCompareMask.html>
- `fn cmd_set_stencil_write_mask(self: &Self, command_buffer: vk::CommandBuffer, face_mask: vk::StencilFaceFlags, write_mask: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetStencilWriteMask.html>
- `fn cmd_set_stencil_reference(self: &Self, command_buffer: vk::CommandBuffer, face_mask: vk::StencilFaceFlags, reference: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetStencilReference.html>
- `fn get_query_pool_results<T>(self: &Self, query_pool: vk::QueryPool, first_query: u32, data: & mut [T], flags: vk::QueryResultFlags) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetQueryPoolResults.html>
- `fn cmd_begin_query(self: &Self, command_buffer: vk::CommandBuffer, query_pool: vk::QueryPool, query: u32, flags: vk::QueryControlFlags)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdBeginQuery.html>
- `fn cmd_end_query(self: &Self, command_buffer: vk::CommandBuffer, query_pool: vk::QueryPool, query: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdEndQuery.html>
- `fn cmd_reset_query_pool(self: &Self, command_buffer: vk::CommandBuffer, pool: vk::QueryPool, first_query: u32, query_count: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdResetQueryPool.html>
- `fn cmd_write_timestamp(self: &Self, command_buffer: vk::CommandBuffer, pipeline_stage: vk::PipelineStageFlags, query_pool: vk::QueryPool, query: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdWriteTimestamp.html>
- `fn create_semaphore(self: &Self, create_info: &vk::SemaphoreCreateInfo, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::Semaphore>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateSemaphore.html>
- `fn create_graphics_pipelines(self: &Self, pipeline_cache: vk::PipelineCache, create_infos: &[vk::GraphicsPipelineCreateInfo], allocation_callbacks: Option<&vk::AllocationCallbacks>) -> Result<Vec<vk::Pipeline>, (Vec<vk::Pipeline>, vk::Result)>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateGraphicsPipelines.html>
- `fn create_compute_pipelines(self: &Self, pipeline_cache: vk::PipelineCache, create_infos: &[vk::ComputePipelineCreateInfo], allocation_callbacks: Option<&vk::AllocationCallbacks>) -> Result<Vec<vk::Pipeline>, (Vec<vk::Pipeline>, vk::Result)>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateComputePipelines.html>
- `fn create_buffer(self: &Self, create_info: &vk::BufferCreateInfo, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::Buffer>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateBuffer.html>
- `fn create_pipeline_layout(self: &Self, create_info: &vk::PipelineLayoutCreateInfo, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::PipelineLayout>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreatePipelineLayout.html>
- `fn create_pipeline_cache(self: &Self, create_info: &vk::PipelineCacheCreateInfo, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::PipelineCache>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreatePipelineCache.html>
- `fn get_pipeline_cache_data(self: &Self, pipeline_cache: vk::PipelineCache) -> VkResult<Vec<u8>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPipelineCacheData.html>
- `fn merge_pipeline_caches(self: &Self, dst_cache: vk::PipelineCache, src_caches: &[vk::PipelineCache]) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkMergePipelineCaches.html>
- `fn map_memory(self: &Self, memory: vk::DeviceMemory, offset: vk::DeviceSize, size: vk::DeviceSize, flags: vk::MemoryMapFlags) -> VkResult<*mut ffi::c_void>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkMapMemory.html>
- `fn unmap_memory(self: &Self, memory: vk::DeviceMemory)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkUnmapMemory.html>
- `fn invalidate_mapped_memory_ranges(self: &Self, ranges: &[vk::MappedMemoryRange]) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkInvalidateMappedMemoryRanges.html>
- `fn flush_mapped_memory_ranges(self: &Self, ranges: &[vk::MappedMemoryRange]) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkFlushMappedMemoryRanges.html>
- `fn create_framebuffer(self: &Self, create_info: &vk::FramebufferCreateInfo, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::Framebuffer>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateFramebuffer.html>
- `fn get_device_queue(self: &Self, queue_family_index: u32, queue_index: u32) -> vk::Queue` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDeviceQueue.html>
- `fn cmd_pipeline_barrier(self: &Self, command_buffer: vk::CommandBuffer, src_stage_mask: vk::PipelineStageFlags, dst_stage_mask: vk::PipelineStageFlags, dependency_flags: vk::DependencyFlags, memory_barriers: &[vk::MemoryBarrier], buffer_memory_barriers: &[vk::BufferMemoryBarrier], image_memory_barriers: &[vk::ImageMemoryBarrier])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdPipelineBarrier.html>
- `fn create_render_pass(self: &Self, create_info: &vk::RenderPassCreateInfo, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::RenderPass>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateRenderPass.html>
- `fn begin_command_buffer(self: &Self, command_buffer: vk::CommandBuffer, begin_info: &vk::CommandBufferBeginInfo) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkBeginCommandBuffer.html>
- `fn end_command_buffer(self: &Self, command_buffer: vk::CommandBuffer) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkEndCommandBuffer.html>
- `fn wait_for_fences(self: &Self, fences: &[vk::Fence], wait_all: bool, timeout: u64) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkWaitForFences.html>
- `fn get_fence_status(self: &Self, fence: vk::Fence) -> VkResult<bool>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetFenceStatus.html>
- `fn queue_wait_idle(self: &Self, queue: vk::Queue) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkQueueWaitIdle.html>
- `fn queue_submit(self: &Self, queue: vk::Queue, submits: &[vk::SubmitInfo], fence: vk::Fence) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkQueueSubmit.html>
- `fn queue_bind_sparse(self: &Self, queue: vk::Queue, bind_info: &[vk::BindSparseInfo], fence: vk::Fence) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkQueueBindSparse.html>
- `fn create_buffer_view(self: &Self, create_info: &vk::BufferViewCreateInfo, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::BufferView>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateBufferView.html>
- `fn destroy_buffer_view(self: &Self, buffer_view: vk::BufferView, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyBufferView.html>
- `fn create_image_view(self: &Self, create_info: &vk::ImageViewCreateInfo, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::ImageView>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateImageView.html>
- `fn allocate_command_buffers(self: &Self, allocate_info: &vk::CommandBufferAllocateInfo) -> VkResult<Vec<vk::CommandBuffer>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkAllocateCommandBuffers.html>
- `fn create_command_pool(self: &Self, create_info: &vk::CommandPoolCreateInfo, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::CommandPool>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateCommandPool.html>
- `fn create_query_pool(self: &Self, create_info: &vk::QueryPoolCreateInfo, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::QueryPool>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateQueryPool.html>
- `fn create_image(self: &Self, create_info: &vk::ImageCreateInfo, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::Image>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateImage.html>
- `fn get_image_subresource_layout(self: &Self, image: vk::Image, subresource: vk::ImageSubresource) -> vk::SubresourceLayout` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetImageSubresourceLayout.html>
- `fn get_image_memory_requirements(self: &Self, image: vk::Image) -> vk::MemoryRequirements` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetImageMemoryRequirements.html>
- `fn get_buffer_memory_requirements(self: &Self, buffer: vk::Buffer) -> vk::MemoryRequirements` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetBufferMemoryRequirements.html>
- `fn allocate_memory(self: &Self, allocate_info: &vk::MemoryAllocateInfo, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::DeviceMemory>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkAllocateMemory.html>
- `fn create_shader_module(self: &Self, create_info: &vk::ShaderModuleCreateInfo, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::ShaderModule>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateShaderModule.html>
- `fn create_fence(self: &Self, create_info: &vk::FenceCreateInfo, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::Fence>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateFence.html>
- `fn bind_buffer_memory(self: &Self, buffer: vk::Buffer, device_memory: vk::DeviceMemory, offset: vk::DeviceSize) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkBindBufferMemory.html>
- `fn bind_image_memory(self: &Self, image: vk::Image, device_memory: vk::DeviceMemory, offset: vk::DeviceSize) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkBindImageMemory.html>
- `fn get_render_area_granularity(self: &Self, render_pass: vk::RenderPass) -> vk::Extent2D` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetRenderAreaGranularity.html>
- `fn get_device_memory_commitment(self: &Self, memory: vk::DeviceMemory) -> vk::DeviceSize` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDeviceMemoryCommitment.html>
- `fn get_image_sparse_memory_requirements(self: &Self, image: vk::Image) -> Vec<vk::SparseImageMemoryRequirements>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetImageSparseMemoryRequirements.html>
- `fn fp_v1_2(self: &Self) -> &crate::DeviceFnV1_2`
- `fn cmd_draw_indirect_count(self: &Self, command_buffer: vk::CommandBuffer, buffer: vk::Buffer, offset: vk::DeviceSize, count_buffer: vk::Buffer, count_buffer_offset: vk::DeviceSize, max_draw_count: u32, stride: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdDrawIndirectCount.html>
- `fn cmd_draw_indexed_indirect_count(self: &Self, command_buffer: vk::CommandBuffer, buffer: vk::Buffer, offset: vk::DeviceSize, count_buffer: vk::Buffer, count_buffer_offset: vk::DeviceSize, max_draw_count: u32, stride: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdDrawIndexedIndirectCount.html>
- `fn create_render_pass2(self: &Self, create_info: &vk::RenderPassCreateInfo2, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::RenderPass>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateRenderPass2.html>
- `fn cmd_begin_render_pass2(self: &Self, command_buffer: vk::CommandBuffer, render_pass_begin_info: &vk::RenderPassBeginInfo, subpass_begin_info: &vk::SubpassBeginInfo)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdBeginRenderPass2.html>
- `fn cmd_next_subpass2(self: &Self, command_buffer: vk::CommandBuffer, subpass_begin_info: &vk::SubpassBeginInfo, subpass_end_info: &vk::SubpassEndInfo)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdNextSubpass2.html>
- `fn cmd_end_render_pass2(self: &Self, command_buffer: vk::CommandBuffer, subpass_end_info: &vk::SubpassEndInfo)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdEndRenderPass2.html>
- `fn reset_query_pool(self: &Self, query_pool: vk::QueryPool, first_query: u32, query_count: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkResetQueryPool.html>
- `fn get_semaphore_counter_value(self: &Self, semaphore: vk::Semaphore) -> VkResult<u64>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetSemaphoreCounterValue.html>
- `fn wait_semaphores(self: &Self, wait_info: &vk::SemaphoreWaitInfo, timeout: u64) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkWaitSemaphores.html>
- `fn signal_semaphore(self: &Self, signal_info: &vk::SemaphoreSignalInfo) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkSignalSemaphore.html>
- `fn get_buffer_device_address(self: &Self, info: &vk::BufferDeviceAddressInfo) -> vk::DeviceAddress` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetBufferDeviceAddress.html>
- `fn get_buffer_opaque_capture_address(self: &Self, info: &vk::BufferDeviceAddressInfo) -> u64` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetBufferOpaqueCaptureAddress.html>
- `fn get_device_memory_opaque_capture_address(self: &Self, info: &vk::DeviceMemoryOpaqueCaptureAddressInfo) -> u64` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDeviceMemoryOpaqueCaptureAddress.html>
- `fn fp_v1_3(self: &Self) -> &crate::DeviceFnV1_3`
- `fn create_private_data_slot(self: &Self, create_info: &vk::PrivateDataSlotCreateInfo, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::PrivateDataSlot>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreatePrivateDataSlot.html>
- `fn destroy_private_data_slot(self: &Self, private_data_slot: vk::PrivateDataSlot, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyPrivateDataSlot.html>
- `fn set_private_data<T>(self: &Self, object: T, private_data_slot: vk::PrivateDataSlot, data: u64) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkSetPrivateData.html>
- `fn get_private_data<T>(self: &Self, object: T, private_data_slot: vk::PrivateDataSlot) -> u64` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPrivateData.html>
- `fn cmd_pipeline_barrier2(self: &Self, command_buffer: vk::CommandBuffer, dependency_info: &vk::DependencyInfo)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdPipelineBarrier2.html>
- `fn cmd_reset_event2(self: &Self, command_buffer: vk::CommandBuffer, event: vk::Event, stage_mask: vk::PipelineStageFlags2)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdResetEvent2.html>
- `fn cmd_set_event2(self: &Self, command_buffer: vk::CommandBuffer, event: vk::Event, dependency_info: &vk::DependencyInfo)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetEvent2.html>
- `fn cmd_wait_events2(self: &Self, command_buffer: vk::CommandBuffer, events: &[vk::Event], dependency_infos: &[vk::DependencyInfo])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdWaitEvents2.html>
- `fn cmd_write_timestamp2(self: &Self, command_buffer: vk::CommandBuffer, stage: vk::PipelineStageFlags2, query_pool: vk::QueryPool, query: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdWriteTimestamp2.html>
- `fn queue_submit2(self: &Self, queue: vk::Queue, submits: &[vk::SubmitInfo2], fence: vk::Fence) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkQueueSubmit2.html>
- `fn cmd_copy_buffer2(self: &Self, command_buffer: vk::CommandBuffer, copy_buffer_info: &vk::CopyBufferInfo2)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdCopyBuffer2.html>
- `fn cmd_copy_image2(self: &Self, command_buffer: vk::CommandBuffer, copy_image_info: &vk::CopyImageInfo2)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdCopyImage2.html>
- `fn cmd_copy_buffer_to_image2(self: &Self, command_buffer: vk::CommandBuffer, copy_buffer_to_image_info: &vk::CopyBufferToImageInfo2)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdCopyBufferToImage2.html>
- `fn cmd_copy_image_to_buffer2(self: &Self, command_buffer: vk::CommandBuffer, copy_image_to_buffer_info: &vk::CopyImageToBufferInfo2)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdCopyImageToBuffer2.html>
- `fn cmd_blit_image2(self: &Self, command_buffer: vk::CommandBuffer, blit_image_info: &vk::BlitImageInfo2)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdBlitImage2.html>
- `fn cmd_resolve_image2(self: &Self, command_buffer: vk::CommandBuffer, resolve_image_info: &vk::ResolveImageInfo2)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdResolveImage2.html>
- `fn cmd_begin_rendering(self: &Self, command_buffer: vk::CommandBuffer, rendering_info: &vk::RenderingInfo)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdBeginRendering.html>
- `fn cmd_end_rendering(self: &Self, command_buffer: vk::CommandBuffer)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdEndRendering.html>
- `fn cmd_set_cull_mode(self: &Self, command_buffer: vk::CommandBuffer, cull_mode: vk::CullModeFlags)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetCullMode.html>
- `fn cmd_set_front_face(self: &Self, command_buffer: vk::CommandBuffer, front_face: vk::FrontFace)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetFrontFace.html>
- `fn cmd_set_primitive_topology(self: &Self, command_buffer: vk::CommandBuffer, primitive_topology: vk::PrimitiveTopology)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetPrimitiveTopology.html>
- `fn cmd_set_viewport_with_count(self: &Self, command_buffer: vk::CommandBuffer, viewports: &[vk::Viewport])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetViewportWithCount.html>
- `fn cmd_set_scissor_with_count(self: &Self, command_buffer: vk::CommandBuffer, scissors: &[vk::Rect2D])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetScissorWithCount.html>
- `fn cmd_bind_vertex_buffers2(self: &Self, command_buffer: vk::CommandBuffer, first_binding: u32, buffers: &[vk::Buffer], offsets: &[vk::DeviceSize], sizes: Option<&[vk::DeviceSize]>, strides: Option<&[vk::DeviceSize]>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdBindVertexBuffers2.html>
- `fn cmd_set_depth_test_enable(self: &Self, command_buffer: vk::CommandBuffer, depth_test_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetDepthTestEnable.html>
- `fn cmd_set_depth_write_enable(self: &Self, command_buffer: vk::CommandBuffer, depth_write_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetDepthWriteEnable.html>
- `fn cmd_set_depth_compare_op(self: &Self, command_buffer: vk::CommandBuffer, depth_compare_op: vk::CompareOp)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetDepthCompareOp.html>
- `fn cmd_set_depth_bounds_test_enable(self: &Self, command_buffer: vk::CommandBuffer, depth_bounds_test_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetDepthBoundsTestEnable.html>
- `fn cmd_set_stencil_test_enable(self: &Self, command_buffer: vk::CommandBuffer, stencil_test_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetStencilTestEnable.html>
- `fn cmd_set_stencil_op(self: &Self, command_buffer: vk::CommandBuffer, face_mask: vk::StencilFaceFlags, fail_op: vk::StencilOp, pass_op: vk::StencilOp, depth_fail_op: vk::StencilOp, compare_op: vk::CompareOp)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetStencilOp.html>
- `fn cmd_set_rasterizer_discard_enable(self: &Self, command_buffer: vk::CommandBuffer, rasterizer_discard_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetRasterizerDiscardEnable.html>
- `fn cmd_set_depth_bias_enable(self: &Self, command_buffer: vk::CommandBuffer, depth_bias_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetDepthBiasEnable.html>
- `fn cmd_set_primitive_restart_enable(self: &Self, command_buffer: vk::CommandBuffer, primitive_restart_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetPrimitiveRestartEnable.html>
- `fn get_device_buffer_memory_requirements(self: &Self, memory_requirements: &vk::DeviceBufferMemoryRequirements, out: & mut vk::MemoryRequirements2)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDeviceBufferMemoryRequirements.html>
- `fn get_device_image_memory_requirements(self: &Self, memory_requirements: &vk::DeviceImageMemoryRequirements, out: & mut vk::MemoryRequirements2)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDeviceImageMemoryRequirements.html>
- `fn get_device_image_sparse_memory_requirements_len(self: &Self, memory_requirements: &vk::DeviceImageMemoryRequirements) -> usize` - Retrieve the number of elements to pass to [`get_device_image_sparse_memory_requirements()`][Self::get_device_image_sparse_memory_requirements()]
- `fn get_device_image_sparse_memory_requirements(self: &Self, memory_requirements: &vk::DeviceImageMemoryRequirements, out: & mut [vk::SparseImageMemoryRequirements2])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDeviceImageSparseMemoryRequirements.html>
- `fn fp_v1_1(self: &Self) -> &crate::DeviceFnV1_1`
- `fn bind_buffer_memory2(self: &Self, bind_infos: &[vk::BindBufferMemoryInfo]) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkBindBufferMemory2.html>
- `fn bind_image_memory2(self: &Self, bind_infos: &[vk::BindImageMemoryInfo]) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkBindImageMemory2.html>
- `fn get_device_group_peer_memory_features(self: &Self, heap_index: u32, local_device_index: u32, remote_device_index: u32) -> vk::PeerMemoryFeatureFlags` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDeviceGroupPeerMemoryFeatures.html>
- `fn cmd_set_device_mask(self: &Self, command_buffer: vk::CommandBuffer, device_mask: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetDeviceMask.html>
- `fn cmd_dispatch_base(self: &Self, command_buffer: vk::CommandBuffer, base_group_x: u32, base_group_y: u32, base_group_z: u32, group_count_x: u32, group_count_y: u32, group_count_z: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdDispatchBase.html>
- `fn get_image_memory_requirements2(self: &Self, info: &vk::ImageMemoryRequirementsInfo2, out: & mut vk::MemoryRequirements2)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetImageMemoryRequirements2.html>
- `fn get_buffer_memory_requirements2(self: &Self, info: &vk::BufferMemoryRequirementsInfo2, out: & mut vk::MemoryRequirements2)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetBufferMemoryRequirements2.html>
- `fn get_image_sparse_memory_requirements2_len(self: &Self, info: &vk::ImageSparseMemoryRequirementsInfo2) -> usize` - Retrieve the number of elements to pass to [`get_image_sparse_memory_requirements2()`][Self::get_image_sparse_memory_requirements2()]
- `fn get_image_sparse_memory_requirements2(self: &Self, info: &vk::ImageSparseMemoryRequirementsInfo2, out: & mut [vk::SparseImageMemoryRequirements2])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetImageSparseMemoryRequirements2.html>
- `fn trim_command_pool(self: &Self, command_pool: vk::CommandPool, flags: vk::CommandPoolTrimFlags)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkTrimCommandPool.html>
- `fn get_device_queue2(self: &Self, queue_info: &vk::DeviceQueueInfo2) -> vk::Queue` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDeviceQueue2.html>
- `fn create_sampler_ycbcr_conversion(self: &Self, create_info: &vk::SamplerYcbcrConversionCreateInfo, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::SamplerYcbcrConversion>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateSamplerYcbcrConversion.html>
- `fn destroy_sampler_ycbcr_conversion(self: &Self, ycbcr_conversion: vk::SamplerYcbcrConversion, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroySamplerYcbcrConversion.html>
- `fn create_descriptor_update_template(self: &Self, create_info: &vk::DescriptorUpdateTemplateCreateInfo, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::DescriptorUpdateTemplate>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateDescriptorUpdateTemplate.html>
- `fn destroy_descriptor_update_template(self: &Self, descriptor_update_template: vk::DescriptorUpdateTemplate, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyDescriptorUpdateTemplate.html>
- `fn update_descriptor_set_with_template(self: &Self, descriptor_set: vk::DescriptorSet, descriptor_update_template: vk::DescriptorUpdateTemplate, data: *const ffi::c_void)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkUpdateDescriptorSetWithTemplate.html>
- `fn get_descriptor_set_layout_support(self: &Self, create_info: &vk::DescriptorSetLayoutCreateInfo, out: & mut vk::DescriptorSetLayoutSupport)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDescriptorSetLayoutSupport.html>
- `fn load(instance_fn: &crate::InstanceFnV1_0, device: vk::Device) -> Self`
- `fn load_with<impl FnMut(&ffi::CStr) -> *const ffi::c_void>(load_fn: impl Trait, device: vk::Device) -> Self`
- `fn from_parts_1_3(handle: vk::Device, device_fn_1_0: crate::DeviceFnV1_0, device_fn_1_1: crate::DeviceFnV1_1, device_fn_1_2: crate::DeviceFnV1_2, device_fn_1_3: crate::DeviceFnV1_3) -> Self`
- `fn handle(self: &Self) -> vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



