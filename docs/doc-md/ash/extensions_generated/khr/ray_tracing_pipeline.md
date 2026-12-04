**ash > extensions_generated > khr > ray_tracing_pipeline**

# Module: extensions_generated::khr::ray_tracing_pipeline

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_ray_tracing_pipeline device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_ray_tracing_pipeline device-level function pointers

---

## ash::extensions_generated::khr::ray_tracing_pipeline::Device

*Struct*

VK_KHR_ray_tracing_pipeline device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn cmd_trace_rays(self: &Self, command_buffer: vk::CommandBuffer, raygen_shader_binding_tables: &vk::StridedDeviceAddressRegionKHR, miss_shader_binding_tables: &vk::StridedDeviceAddressRegionKHR, hit_shader_binding_tables: &vk::StridedDeviceAddressRegionKHR, callable_shader_binding_tables: &vk::StridedDeviceAddressRegionKHR, width: u32, height: u32, depth: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdTraceRaysKHR.html>
- `fn create_ray_tracing_pipelines(self: &Self, deferred_operation: vk::DeferredOperationKHR, pipeline_cache: vk::PipelineCache, create_infos: &[vk::RayTracingPipelineCreateInfoKHR], allocation_callbacks: Option<&vk::AllocationCallbacks>) -> Result<Vec<vk::Pipeline>, (Vec<vk::Pipeline>, vk::Result)>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateRayTracingPipelinesKHR.html>
- `fn get_ray_tracing_shader_group_handles(self: &Self, pipeline: vk::Pipeline, first_group: u32, group_count: u32, data_size: usize) -> VkResult<Vec<u8>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetRayTracingShaderGroupHandlesKHR.html>
- `fn get_ray_tracing_capture_replay_shader_group_handles(self: &Self, pipeline: vk::Pipeline, first_group: u32, group_count: u32, data_size: usize) -> VkResult<Vec<u8>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetRayTracingCaptureReplayShaderGroupHandlesKHR.html>
- `fn cmd_trace_rays_indirect(self: &Self, command_buffer: vk::CommandBuffer, raygen_shader_binding_table: &vk::StridedDeviceAddressRegionKHR, miss_shader_binding_table: &vk::StridedDeviceAddressRegionKHR, hit_shader_binding_table: &vk::StridedDeviceAddressRegionKHR, callable_shader_binding_table: &vk::StridedDeviceAddressRegionKHR, indirect_device_address: vk::DeviceAddress)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdTraceRaysIndirectKHR.html>
- `fn get_ray_tracing_shader_group_stack_size(self: &Self, pipeline: vk::Pipeline, group: u32, group_shader: vk::ShaderGroupShaderKHR) -> vk::DeviceSize` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetRayTracingShaderGroupStackSizeKHR.html>
- `fn cmd_set_ray_tracing_pipeline_stack_size(self: &Self, command_buffer: vk::CommandBuffer, pipeline_stack_size: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetRayTracingPipelineStackSizeKHR.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::ray_tracing_pipeline::DeviceFn

*Struct*

Raw VK_KHR_ray_tracing_pipeline device-level function pointers

**Fields:**
- `cmd_trace_rays_khr: PFN_vkCmdTraceRaysKHR`
- `create_ray_tracing_pipelines_khr: PFN_vkCreateRayTracingPipelinesKHR`
- `get_ray_tracing_shader_group_handles_khr: PFN_vkGetRayTracingShaderGroupHandlesKHR`
- `get_ray_tracing_capture_replay_shader_group_handles_khr: PFN_vkGetRayTracingCaptureReplayShaderGroupHandlesKHR`
- `cmd_trace_rays_indirect_khr: PFN_vkCmdTraceRaysIndirectKHR`
- `get_ray_tracing_shader_group_stack_size_khr: PFN_vkGetRayTracingShaderGroupStackSizeKHR`
- `cmd_set_ray_tracing_pipeline_stack_size_khr: PFN_vkCmdSetRayTracingPipelineStackSizeKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



