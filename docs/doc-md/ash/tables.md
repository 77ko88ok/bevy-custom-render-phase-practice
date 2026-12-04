**ash > tables**

# Module: tables

## Contents

**Structs**

- [`DeviceFnV1_0`](#devicefnv1_0) - Raw Vulkan 1 device-level function pointers
- [`DeviceFnV1_1`](#devicefnv1_1) - Raw Vulkan 1.1 device-level function pointers
- [`DeviceFnV1_2`](#devicefnv1_2) - Raw Vulkan 1.2 device-level function pointers
- [`DeviceFnV1_3`](#devicefnv1_3) - Raw Vulkan 1.3 device-level function pointers
- [`EntryFnV1_0`](#entryfnv1_0) - Raw Vulkan 1 entry point function pointers
- [`EntryFnV1_1`](#entryfnv1_1) - Raw Vulkan 1.1 entry point function pointers
- [`EntryFnV1_2`](#entryfnv1_2) - Raw Vulkan 1.2 entry point function pointers
- [`EntryFnV1_3`](#entryfnv1_3) - Raw Vulkan 1.3 entry point function pointers
- [`InstanceFnV1_0`](#instancefnv1_0) - Raw Vulkan 1 instance-level function pointers
- [`InstanceFnV1_1`](#instancefnv1_1) - Raw Vulkan 1.1 instance-level function pointers
- [`InstanceFnV1_2`](#instancefnv1_2) - Raw Vulkan 1.2 instance-level function pointers
- [`InstanceFnV1_3`](#instancefnv1_3) - Raw Vulkan 1.3 instance-level function pointers
- [`StaticFn`](#staticfn) - Raw Vulkan 1 static function pointers

---

## ash::tables::DeviceFnV1_0

*Struct*

Raw Vulkan 1 device-level function pointers

**Fields:**
- `destroy_device: PFN_vkDestroyDevice`
- `get_device_queue: PFN_vkGetDeviceQueue`
- `queue_submit: PFN_vkQueueSubmit`
- `queue_wait_idle: PFN_vkQueueWaitIdle`
- `device_wait_idle: PFN_vkDeviceWaitIdle`
- `allocate_memory: PFN_vkAllocateMemory`
- `free_memory: PFN_vkFreeMemory`
- `map_memory: PFN_vkMapMemory`
- `unmap_memory: PFN_vkUnmapMemory`
- `flush_mapped_memory_ranges: PFN_vkFlushMappedMemoryRanges`
- `invalidate_mapped_memory_ranges: PFN_vkInvalidateMappedMemoryRanges`
- `get_device_memory_commitment: PFN_vkGetDeviceMemoryCommitment`
- `bind_buffer_memory: PFN_vkBindBufferMemory`
- `bind_image_memory: PFN_vkBindImageMemory`
- `get_buffer_memory_requirements: PFN_vkGetBufferMemoryRequirements`
- `get_image_memory_requirements: PFN_vkGetImageMemoryRequirements`
- `get_image_sparse_memory_requirements: PFN_vkGetImageSparseMemoryRequirements`
- `queue_bind_sparse: PFN_vkQueueBindSparse`
- `create_fence: PFN_vkCreateFence`
- `destroy_fence: PFN_vkDestroyFence`
- `reset_fences: PFN_vkResetFences`
- `get_fence_status: PFN_vkGetFenceStatus`
- `wait_for_fences: PFN_vkWaitForFences`
- `create_semaphore: PFN_vkCreateSemaphore`
- `destroy_semaphore: PFN_vkDestroySemaphore`
- `create_event: PFN_vkCreateEvent`
- `destroy_event: PFN_vkDestroyEvent`
- `get_event_status: PFN_vkGetEventStatus`
- `set_event: PFN_vkSetEvent`
- `reset_event: PFN_vkResetEvent`
- `create_query_pool: PFN_vkCreateQueryPool`
- `destroy_query_pool: PFN_vkDestroyQueryPool`
- `get_query_pool_results: PFN_vkGetQueryPoolResults`
- `create_buffer: PFN_vkCreateBuffer`
- `destroy_buffer: PFN_vkDestroyBuffer`
- `create_buffer_view: PFN_vkCreateBufferView`
- `destroy_buffer_view: PFN_vkDestroyBufferView`
- `create_image: PFN_vkCreateImage`
- `destroy_image: PFN_vkDestroyImage`
- `get_image_subresource_layout: PFN_vkGetImageSubresourceLayout`
- `create_image_view: PFN_vkCreateImageView`
- `destroy_image_view: PFN_vkDestroyImageView`
- `create_shader_module: PFN_vkCreateShaderModule`
- `destroy_shader_module: PFN_vkDestroyShaderModule`
- `create_pipeline_cache: PFN_vkCreatePipelineCache`
- `destroy_pipeline_cache: PFN_vkDestroyPipelineCache`
- `get_pipeline_cache_data: PFN_vkGetPipelineCacheData`
- `merge_pipeline_caches: PFN_vkMergePipelineCaches`
- `create_graphics_pipelines: PFN_vkCreateGraphicsPipelines`
- `create_compute_pipelines: PFN_vkCreateComputePipelines`
- `destroy_pipeline: PFN_vkDestroyPipeline`
- `create_pipeline_layout: PFN_vkCreatePipelineLayout`
- `destroy_pipeline_layout: PFN_vkDestroyPipelineLayout`
- `create_sampler: PFN_vkCreateSampler`
- `destroy_sampler: PFN_vkDestroySampler`
- `create_descriptor_set_layout: PFN_vkCreateDescriptorSetLayout`
- `destroy_descriptor_set_layout: PFN_vkDestroyDescriptorSetLayout`
- `create_descriptor_pool: PFN_vkCreateDescriptorPool`
- `destroy_descriptor_pool: PFN_vkDestroyDescriptorPool`
- `reset_descriptor_pool: PFN_vkResetDescriptorPool`
- `allocate_descriptor_sets: PFN_vkAllocateDescriptorSets`
- `free_descriptor_sets: PFN_vkFreeDescriptorSets`
- `update_descriptor_sets: PFN_vkUpdateDescriptorSets`
- `create_framebuffer: PFN_vkCreateFramebuffer`
- `destroy_framebuffer: PFN_vkDestroyFramebuffer`
- `create_render_pass: PFN_vkCreateRenderPass`
- `destroy_render_pass: PFN_vkDestroyRenderPass`
- `get_render_area_granularity: PFN_vkGetRenderAreaGranularity`
- `create_command_pool: PFN_vkCreateCommandPool`
- `destroy_command_pool: PFN_vkDestroyCommandPool`
- `reset_command_pool: PFN_vkResetCommandPool`
- `allocate_command_buffers: PFN_vkAllocateCommandBuffers`
- `free_command_buffers: PFN_vkFreeCommandBuffers`
- `begin_command_buffer: PFN_vkBeginCommandBuffer`
- `end_command_buffer: PFN_vkEndCommandBuffer`
- `reset_command_buffer: PFN_vkResetCommandBuffer`
- `cmd_bind_pipeline: PFN_vkCmdBindPipeline`
- `cmd_set_viewport: PFN_vkCmdSetViewport`
- `cmd_set_scissor: PFN_vkCmdSetScissor`
- `cmd_set_line_width: PFN_vkCmdSetLineWidth`
- `cmd_set_depth_bias: PFN_vkCmdSetDepthBias`
- `cmd_set_blend_constants: PFN_vkCmdSetBlendConstants`
- `cmd_set_depth_bounds: PFN_vkCmdSetDepthBounds`
- `cmd_set_stencil_compare_mask: PFN_vkCmdSetStencilCompareMask`
- `cmd_set_stencil_write_mask: PFN_vkCmdSetStencilWriteMask`
- `cmd_set_stencil_reference: PFN_vkCmdSetStencilReference`
- `cmd_bind_descriptor_sets: PFN_vkCmdBindDescriptorSets`
- `cmd_bind_index_buffer: PFN_vkCmdBindIndexBuffer`
- `cmd_bind_vertex_buffers: PFN_vkCmdBindVertexBuffers`
- `cmd_draw: PFN_vkCmdDraw`
- `cmd_draw_indexed: PFN_vkCmdDrawIndexed`
- `cmd_draw_indirect: PFN_vkCmdDrawIndirect`
- `cmd_draw_indexed_indirect: PFN_vkCmdDrawIndexedIndirect`
- `cmd_dispatch: PFN_vkCmdDispatch`
- `cmd_dispatch_indirect: PFN_vkCmdDispatchIndirect`
- `cmd_copy_buffer: PFN_vkCmdCopyBuffer`
- `cmd_copy_image: PFN_vkCmdCopyImage`
- `cmd_blit_image: PFN_vkCmdBlitImage`
- `cmd_copy_buffer_to_image: PFN_vkCmdCopyBufferToImage`
- `cmd_copy_image_to_buffer: PFN_vkCmdCopyImageToBuffer`
- `cmd_update_buffer: PFN_vkCmdUpdateBuffer`
- `cmd_fill_buffer: PFN_vkCmdFillBuffer`
- `cmd_clear_color_image: PFN_vkCmdClearColorImage`
- `cmd_clear_depth_stencil_image: PFN_vkCmdClearDepthStencilImage`
- `cmd_clear_attachments: PFN_vkCmdClearAttachments`
- `cmd_resolve_image: PFN_vkCmdResolveImage`
- `cmd_set_event: PFN_vkCmdSetEvent`
- `cmd_reset_event: PFN_vkCmdResetEvent`
- `cmd_wait_events: PFN_vkCmdWaitEvents`
- `cmd_pipeline_barrier: PFN_vkCmdPipelineBarrier`
- `cmd_begin_query: PFN_vkCmdBeginQuery`
- `cmd_end_query: PFN_vkCmdEndQuery`
- `cmd_reset_query_pool: PFN_vkCmdResetQueryPool`
- `cmd_write_timestamp: PFN_vkCmdWriteTimestamp`
- `cmd_copy_query_pool_results: PFN_vkCmdCopyQueryPoolResults`
- `cmd_push_constants: PFN_vkCmdPushConstants`
- `cmd_begin_render_pass: PFN_vkCmdBeginRenderPass`
- `cmd_next_subpass: PFN_vkCmdNextSubpass`
- `cmd_end_render_pass: PFN_vkCmdEndRenderPass`
- `cmd_execute_commands: PFN_vkCmdExecuteCommands`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::tables::DeviceFnV1_1

*Struct*

Raw Vulkan 1.1 device-level function pointers

**Fields:**
- `bind_buffer_memory2: PFN_vkBindBufferMemory2`
- `bind_image_memory2: PFN_vkBindImageMemory2`
- `get_device_group_peer_memory_features: PFN_vkGetDeviceGroupPeerMemoryFeatures`
- `cmd_set_device_mask: PFN_vkCmdSetDeviceMask`
- `cmd_dispatch_base: PFN_vkCmdDispatchBase`
- `get_image_memory_requirements2: PFN_vkGetImageMemoryRequirements2`
- `get_buffer_memory_requirements2: PFN_vkGetBufferMemoryRequirements2`
- `get_image_sparse_memory_requirements2: PFN_vkGetImageSparseMemoryRequirements2`
- `trim_command_pool: PFN_vkTrimCommandPool`
- `get_device_queue2: PFN_vkGetDeviceQueue2`
- `create_sampler_ycbcr_conversion: PFN_vkCreateSamplerYcbcrConversion`
- `destroy_sampler_ycbcr_conversion: PFN_vkDestroySamplerYcbcrConversion`
- `create_descriptor_update_template: PFN_vkCreateDescriptorUpdateTemplate`
- `destroy_descriptor_update_template: PFN_vkDestroyDescriptorUpdateTemplate`
- `update_descriptor_set_with_template: PFN_vkUpdateDescriptorSetWithTemplate`
- `get_descriptor_set_layout_support: PFN_vkGetDescriptorSetLayoutSupport`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::tables::DeviceFnV1_2

*Struct*

Raw Vulkan 1.2 device-level function pointers

**Fields:**
- `cmd_draw_indirect_count: PFN_vkCmdDrawIndirectCount`
- `cmd_draw_indexed_indirect_count: PFN_vkCmdDrawIndexedIndirectCount`
- `create_render_pass2: PFN_vkCreateRenderPass2`
- `cmd_begin_render_pass2: PFN_vkCmdBeginRenderPass2`
- `cmd_next_subpass2: PFN_vkCmdNextSubpass2`
- `cmd_end_render_pass2: PFN_vkCmdEndRenderPass2`
- `reset_query_pool: PFN_vkResetQueryPool`
- `get_semaphore_counter_value: PFN_vkGetSemaphoreCounterValue`
- `wait_semaphores: PFN_vkWaitSemaphores`
- `signal_semaphore: PFN_vkSignalSemaphore`
- `get_buffer_device_address: PFN_vkGetBufferDeviceAddress`
- `get_buffer_opaque_capture_address: PFN_vkGetBufferOpaqueCaptureAddress`
- `get_device_memory_opaque_capture_address: PFN_vkGetDeviceMemoryOpaqueCaptureAddress`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::tables::DeviceFnV1_3

*Struct*

Raw Vulkan 1.3 device-level function pointers

**Fields:**
- `create_private_data_slot: PFN_vkCreatePrivateDataSlot`
- `destroy_private_data_slot: PFN_vkDestroyPrivateDataSlot`
- `set_private_data: PFN_vkSetPrivateData`
- `get_private_data: PFN_vkGetPrivateData`
- `cmd_set_event2: PFN_vkCmdSetEvent2`
- `cmd_reset_event2: PFN_vkCmdResetEvent2`
- `cmd_wait_events2: PFN_vkCmdWaitEvents2`
- `cmd_pipeline_barrier2: PFN_vkCmdPipelineBarrier2`
- `cmd_write_timestamp2: PFN_vkCmdWriteTimestamp2`
- `queue_submit2: PFN_vkQueueSubmit2`
- `cmd_copy_buffer2: PFN_vkCmdCopyBuffer2`
- `cmd_copy_image2: PFN_vkCmdCopyImage2`
- `cmd_copy_buffer_to_image2: PFN_vkCmdCopyBufferToImage2`
- `cmd_copy_image_to_buffer2: PFN_vkCmdCopyImageToBuffer2`
- `cmd_blit_image2: PFN_vkCmdBlitImage2`
- `cmd_resolve_image2: PFN_vkCmdResolveImage2`
- `cmd_begin_rendering: PFN_vkCmdBeginRendering`
- `cmd_end_rendering: PFN_vkCmdEndRendering`
- `cmd_set_cull_mode: PFN_vkCmdSetCullMode`
- `cmd_set_front_face: PFN_vkCmdSetFrontFace`
- `cmd_set_primitive_topology: PFN_vkCmdSetPrimitiveTopology`
- `cmd_set_viewport_with_count: PFN_vkCmdSetViewportWithCount`
- `cmd_set_scissor_with_count: PFN_vkCmdSetScissorWithCount`
- `cmd_bind_vertex_buffers2: PFN_vkCmdBindVertexBuffers2`
- `cmd_set_depth_test_enable: PFN_vkCmdSetDepthTestEnable`
- `cmd_set_depth_write_enable: PFN_vkCmdSetDepthWriteEnable`
- `cmd_set_depth_compare_op: PFN_vkCmdSetDepthCompareOp`
- `cmd_set_depth_bounds_test_enable: PFN_vkCmdSetDepthBoundsTestEnable`
- `cmd_set_stencil_test_enable: PFN_vkCmdSetStencilTestEnable`
- `cmd_set_stencil_op: PFN_vkCmdSetStencilOp`
- `cmd_set_rasterizer_discard_enable: PFN_vkCmdSetRasterizerDiscardEnable`
- `cmd_set_depth_bias_enable: PFN_vkCmdSetDepthBiasEnable`
- `cmd_set_primitive_restart_enable: PFN_vkCmdSetPrimitiveRestartEnable`
- `get_device_buffer_memory_requirements: PFN_vkGetDeviceBufferMemoryRequirements`
- `get_device_image_memory_requirements: PFN_vkGetDeviceImageMemoryRequirements`
- `get_device_image_sparse_memory_requirements: PFN_vkGetDeviceImageSparseMemoryRequirements`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::tables::EntryFnV1_0

*Struct*

Raw Vulkan 1 entry point function pointers

**Fields:**
- `create_instance: PFN_vkCreateInstance`
- `enumerate_instance_extension_properties: PFN_vkEnumerateInstanceExtensionProperties`
- `enumerate_instance_layer_properties: PFN_vkEnumerateInstanceLayerProperties`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::tables::EntryFnV1_1

*Struct*

Raw Vulkan 1.1 entry point function pointers

**Fields:**
- `enumerate_instance_version: PFN_vkEnumerateInstanceVersion`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::tables::EntryFnV1_2

*Struct*

Raw Vulkan 1.2 entry point function pointers

**Unit Struct**

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::tables::EntryFnV1_3

*Struct*

Raw Vulkan 1.3 entry point function pointers

**Unit Struct**

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::tables::InstanceFnV1_0

*Struct*

Raw Vulkan 1 instance-level function pointers

**Fields:**
- `destroy_instance: PFN_vkDestroyInstance`
- `enumerate_physical_devices: PFN_vkEnumeratePhysicalDevices`
- `get_physical_device_features: PFN_vkGetPhysicalDeviceFeatures`
- `get_physical_device_format_properties: PFN_vkGetPhysicalDeviceFormatProperties`
- `get_physical_device_image_format_properties: PFN_vkGetPhysicalDeviceImageFormatProperties`
- `get_physical_device_properties: PFN_vkGetPhysicalDeviceProperties`
- `get_physical_device_queue_family_properties: PFN_vkGetPhysicalDeviceQueueFamilyProperties`
- `get_physical_device_memory_properties: PFN_vkGetPhysicalDeviceMemoryProperties`
- `get_device_proc_addr: PFN_vkGetDeviceProcAddr`
- `create_device: PFN_vkCreateDevice`
- `enumerate_device_extension_properties: PFN_vkEnumerateDeviceExtensionProperties`
- `enumerate_device_layer_properties: PFN_vkEnumerateDeviceLayerProperties`
- `get_physical_device_sparse_image_format_properties: PFN_vkGetPhysicalDeviceSparseImageFormatProperties`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::tables::InstanceFnV1_1

*Struct*

Raw Vulkan 1.1 instance-level function pointers

**Fields:**
- `enumerate_physical_device_groups: PFN_vkEnumeratePhysicalDeviceGroups`
- `get_physical_device_features2: PFN_vkGetPhysicalDeviceFeatures2`
- `get_physical_device_properties2: PFN_vkGetPhysicalDeviceProperties2`
- `get_physical_device_format_properties2: PFN_vkGetPhysicalDeviceFormatProperties2`
- `get_physical_device_image_format_properties2: PFN_vkGetPhysicalDeviceImageFormatProperties2`
- `get_physical_device_queue_family_properties2: PFN_vkGetPhysicalDeviceQueueFamilyProperties2`
- `get_physical_device_memory_properties2: PFN_vkGetPhysicalDeviceMemoryProperties2`
- `get_physical_device_sparse_image_format_properties2: PFN_vkGetPhysicalDeviceSparseImageFormatProperties2`
- `get_physical_device_external_buffer_properties: PFN_vkGetPhysicalDeviceExternalBufferProperties`
- `get_physical_device_external_fence_properties: PFN_vkGetPhysicalDeviceExternalFenceProperties`
- `get_physical_device_external_semaphore_properties: PFN_vkGetPhysicalDeviceExternalSemaphoreProperties`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::tables::InstanceFnV1_2

*Struct*

Raw Vulkan 1.2 instance-level function pointers

**Unit Struct**

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::tables::InstanceFnV1_3

*Struct*

Raw Vulkan 1.3 instance-level function pointers

**Fields:**
- `get_physical_device_tool_properties: PFN_vkGetPhysicalDeviceToolProperties`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::tables::StaticFn

*Struct*

Raw Vulkan 1 static function pointers

**Fields:**
- `get_instance_proc_addr: PFN_vkGetInstanceProcAddr`

**Methods:**

- `fn load<F>(f: F) -> Self`
- `fn load_checked<F>(_f: F) -> Result<Self, MissingEntryPoint>`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



