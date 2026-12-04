**ash > extensions_generated > khr > synchronization2**

# Module: extensions_generated::khr::synchronization2

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_synchronization2 device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_synchronization2 device-level function pointers

---

## ash::extensions_generated::khr::synchronization2::Device

*Struct*

VK_KHR_synchronization2 device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn cmd_pipeline_barrier2(self: &Self, command_buffer: vk::CommandBuffer, dependency_info: &vk::DependencyInfoKHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdPipelineBarrier2KHR.html>
- `fn cmd_reset_event2(self: &Self, command_buffer: vk::CommandBuffer, event: vk::Event, stage_mask: vk::PipelineStageFlags2KHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdResetEvent2KHR.html>
- `fn cmd_set_event2(self: &Self, command_buffer: vk::CommandBuffer, event: vk::Event, dependency_info: &vk::DependencyInfoKHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetEvent2KHR.html>
- `fn cmd_wait_events2(self: &Self, command_buffer: vk::CommandBuffer, events: &[vk::Event], dependency_infos: &[vk::DependencyInfoKHR])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdWaitEvents2KHR.html>
- `fn cmd_write_timestamp2(self: &Self, command_buffer: vk::CommandBuffer, stage: vk::PipelineStageFlags2KHR, query_pool: vk::QueryPool, query: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdWriteTimestamp2KHR.html>
- `fn queue_submit2(self: &Self, queue: vk::Queue, submits: &[vk::SubmitInfo2KHR], fence: vk::Fence) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkQueueSubmit2KHR.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::synchronization2::DeviceFn

*Struct*

Raw VK_KHR_synchronization2 device-level function pointers

**Fields:**
- `cmd_set_event2_khr: PFN_vkCmdSetEvent2`
- `cmd_reset_event2_khr: PFN_vkCmdResetEvent2`
- `cmd_wait_events2_khr: PFN_vkCmdWaitEvents2`
- `cmd_pipeline_barrier2_khr: PFN_vkCmdPipelineBarrier2`
- `cmd_write_timestamp2_khr: PFN_vkCmdWriteTimestamp2`
- `queue_submit2_khr: PFN_vkQueueSubmit2`
- `cmd_write_buffer_marker2_amd: PFN_vkCmdWriteBufferMarker2AMD`
- `get_queue_checkpoint_data2_nv: PFN_vkGetQueueCheckpointData2NV`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



