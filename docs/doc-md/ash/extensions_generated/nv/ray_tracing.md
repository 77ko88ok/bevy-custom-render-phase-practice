**ash > extensions_generated > nv > ray_tracing**

# Module: extensions_generated::nv::ray_tracing

## Contents

**Structs**

- [`Device`](#device) - VK_NV_ray_tracing device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_NV_ray_tracing device-level function pointers

---

## ash::extensions_generated::nv::ray_tracing::Device

*Struct*

VK_NV_ray_tracing device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn create_acceleration_structure(self: &Self, create_info: &vk::AccelerationStructureCreateInfoNV, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::AccelerationStructureNV>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateAccelerationStructureNV.html>
- `fn destroy_acceleration_structure(self: &Self, accel_struct: vk::AccelerationStructureNV, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyAccelerationStructureNV.html>
- `fn get_acceleration_structure_memory_requirements(self: &Self, info: &vk::AccelerationStructureMemoryRequirementsInfoNV) -> vk::MemoryRequirements2KHR` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetAccelerationStructureMemoryRequirementsNV.html>
- `fn bind_acceleration_structure_memory(self: &Self, bind_info: &[vk::BindAccelerationStructureMemoryInfoNV]) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkBindAccelerationStructureMemoryNV.html>
- `fn cmd_build_acceleration_structure(self: &Self, command_buffer: vk::CommandBuffer, info: &vk::AccelerationStructureInfoNV, instance_data: vk::Buffer, instance_offset: vk::DeviceSize, update: bool, dst: vk::AccelerationStructureNV, src: vk::AccelerationStructureNV, scratch: vk::Buffer, scratch_offset: vk::DeviceSize)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdBuildAccelerationStructureNV.html>
- `fn cmd_copy_acceleration_structure(self: &Self, command_buffer: vk::CommandBuffer, dst: vk::AccelerationStructureNV, src: vk::AccelerationStructureNV, mode: vk::CopyAccelerationStructureModeNV)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdCopyAccelerationStructureNV.html>
- `fn cmd_trace_rays(self: &Self, command_buffer: vk::CommandBuffer, raygen_shader_binding_table_buffer: vk::Buffer, raygen_shader_binding_offset: vk::DeviceSize, miss_shader_binding_table_buffer: vk::Buffer, miss_shader_binding_offset: vk::DeviceSize, miss_shader_binding_stride: vk::DeviceSize, hit_shader_binding_table_buffer: vk::Buffer, hit_shader_binding_offset: vk::DeviceSize, hit_shader_binding_stride: vk::DeviceSize, callable_shader_binding_table_buffer: vk::Buffer, callable_shader_binding_offset: vk::DeviceSize, callable_shader_binding_stride: vk::DeviceSize, width: u32, height: u32, depth: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdTraceRaysNV.html>
- `fn create_ray_tracing_pipelines(self: &Self, pipeline_cache: vk::PipelineCache, create_infos: &[vk::RayTracingPipelineCreateInfoNV], allocation_callbacks: Option<&vk::AllocationCallbacks>) -> Result<Vec<vk::Pipeline>, (Vec<vk::Pipeline>, vk::Result)>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateRayTracingPipelinesNV.html>
- `fn get_ray_tracing_shader_group_handles(self: &Self, pipeline: vk::Pipeline, first_group: u32, group_count: u32, data: & mut [u8]) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetRayTracingShaderGroupHandlesNV.html>
- `fn get_acceleration_structure_handle(self: &Self, accel_struct: vk::AccelerationStructureNV) -> VkResult<u64>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetAccelerationStructureHandleNV.html>
- `fn cmd_write_acceleration_structures_properties(self: &Self, command_buffer: vk::CommandBuffer, structures: &[vk::AccelerationStructureNV], query_type: vk::QueryType, query_pool: vk::QueryPool, first_query: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdWriteAccelerationStructuresPropertiesNV.html>
- `fn compile_deferred(self: &Self, pipeline: vk::Pipeline, shader: u32) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCompileDeferredNV.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::nv::ray_tracing::DeviceFn

*Struct*

Raw VK_NV_ray_tracing device-level function pointers

**Fields:**
- `create_acceleration_structure_nv: PFN_vkCreateAccelerationStructureNV`
- `destroy_acceleration_structure_nv: PFN_vkDestroyAccelerationStructureNV`
- `get_acceleration_structure_memory_requirements_nv: PFN_vkGetAccelerationStructureMemoryRequirementsNV`
- `bind_acceleration_structure_memory_nv: PFN_vkBindAccelerationStructureMemoryNV`
- `cmd_build_acceleration_structure_nv: PFN_vkCmdBuildAccelerationStructureNV`
- `cmd_copy_acceleration_structure_nv: PFN_vkCmdCopyAccelerationStructureNV`
- `cmd_trace_rays_nv: PFN_vkCmdTraceRaysNV`
- `create_ray_tracing_pipelines_nv: PFN_vkCreateRayTracingPipelinesNV`
- `get_ray_tracing_shader_group_handles_nv: PFN_vkGetRayTracingShaderGroupHandlesKHR`
- `get_acceleration_structure_handle_nv: PFN_vkGetAccelerationStructureHandleNV`
- `cmd_write_acceleration_structures_properties_nv: PFN_vkCmdWriteAccelerationStructuresPropertiesNV`
- `compile_deferred_nv: PFN_vkCompileDeferredNV`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



