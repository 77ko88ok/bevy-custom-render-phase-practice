**ash > extensions_generated > khr > acceleration_structure**

# Module: extensions_generated::khr::acceleration_structure

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_acceleration_structure device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_acceleration_structure device-level function pointers

---

## ash::extensions_generated::khr::acceleration_structure::Device

*Struct*

VK_KHR_acceleration_structure device-level functions

**Methods:**

- `fn create_acceleration_structure(self: &Self, create_info: &vk::AccelerationStructureCreateInfoKHR, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::AccelerationStructureKHR>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateAccelerationStructureKHR.html>
- `fn destroy_acceleration_structure(self: &Self, accel_struct: vk::AccelerationStructureKHR, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyAccelerationStructureKHR.html>
- `fn cmd_build_acceleration_structures(self: &Self, command_buffer: vk::CommandBuffer, infos: &[vk::AccelerationStructureBuildGeometryInfoKHR], build_range_infos: &[&[vk::AccelerationStructureBuildRangeInfoKHR]])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdBuildAccelerationStructuresKHR.html>
- `fn cmd_build_acceleration_structures_indirect(self: &Self, command_buffer: vk::CommandBuffer, infos: &[vk::AccelerationStructureBuildGeometryInfoKHR], indirect_device_addresses: &[vk::DeviceAddress], indirect_strides: &[u32], max_primitive_counts: &[&[u32]])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdBuildAccelerationStructuresIndirectKHR.html>
- `fn build_acceleration_structures(self: &Self, deferred_operation: vk::DeferredOperationKHR, infos: &[vk::AccelerationStructureBuildGeometryInfoKHR], build_range_infos: &[&[vk::AccelerationStructureBuildRangeInfoKHR]]) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkBuildAccelerationStructuresKHR.html>
- `fn copy_acceleration_structure(self: &Self, deferred_operation: vk::DeferredOperationKHR, info: &vk::CopyAccelerationStructureInfoKHR) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCopyAccelerationStructureKHR.html>
- `fn copy_acceleration_structure_to_memory(self: &Self, deferred_operation: vk::DeferredOperationKHR, info: &vk::CopyAccelerationStructureToMemoryInfoKHR) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCopyAccelerationStructureToMemoryKHR.html>
- `fn copy_memory_to_acceleration_structure(self: &Self, deferred_operation: vk::DeferredOperationKHR, info: &vk::CopyMemoryToAccelerationStructureInfoKHR) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCopyMemoryToAccelerationStructureKHR.html>
- `fn write_acceleration_structures_properties(self: &Self, acceleration_structures: &[vk::AccelerationStructureKHR], query_type: vk::QueryType, data: & mut [u8], stride: usize) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkWriteAccelerationStructuresPropertiesKHR.html>
- `fn cmd_copy_acceleration_structure(self: &Self, command_buffer: vk::CommandBuffer, info: &vk::CopyAccelerationStructureInfoKHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdCopyAccelerationStructureKHR.html>
- `fn cmd_copy_acceleration_structure_to_memory(self: &Self, command_buffer: vk::CommandBuffer, info: &vk::CopyAccelerationStructureToMemoryInfoKHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdCopyAccelerationStructureToMemoryKHR.html>
- `fn cmd_copy_memory_to_acceleration_structure(self: &Self, command_buffer: vk::CommandBuffer, info: &vk::CopyMemoryToAccelerationStructureInfoKHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdCopyMemoryToAccelerationStructureKHR.html>
- `fn get_acceleration_structure_device_address(self: &Self, info: &vk::AccelerationStructureDeviceAddressInfoKHR) -> vk::DeviceAddress` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetAccelerationStructureHandleKHR.html>
- `fn cmd_write_acceleration_structures_properties(self: &Self, command_buffer: vk::CommandBuffer, structures: &[vk::AccelerationStructureKHR], query_type: vk::QueryType, query_pool: vk::QueryPool, first_query: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdWriteAccelerationStructuresPropertiesKHR.html>
- `fn get_device_acceleration_structure_compatibility(self: &Self, version: &vk::AccelerationStructureVersionInfoKHR) -> vk::AccelerationStructureCompatibilityKHR` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDeviceAccelerationStructureCompatibilityKHR.html>
- `fn get_acceleration_structure_build_sizes(self: &Self, build_type: vk::AccelerationStructureBuildTypeKHR, build_info: &vk::AccelerationStructureBuildGeometryInfoKHR, max_primitive_counts: &[u32], size_info: & mut vk::AccelerationStructureBuildSizesInfoKHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetAccelerationStructureBuildSizesKHR.html>
- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::acceleration_structure::DeviceFn

*Struct*

Raw VK_KHR_acceleration_structure device-level function pointers

**Fields:**
- `create_acceleration_structure_khr: PFN_vkCreateAccelerationStructureKHR`
- `destroy_acceleration_structure_khr: PFN_vkDestroyAccelerationStructureKHR`
- `cmd_build_acceleration_structures_khr: PFN_vkCmdBuildAccelerationStructuresKHR`
- `cmd_build_acceleration_structures_indirect_khr: PFN_vkCmdBuildAccelerationStructuresIndirectKHR`
- `build_acceleration_structures_khr: PFN_vkBuildAccelerationStructuresKHR`
- `copy_acceleration_structure_khr: PFN_vkCopyAccelerationStructureKHR`
- `copy_acceleration_structure_to_memory_khr: PFN_vkCopyAccelerationStructureToMemoryKHR`
- `copy_memory_to_acceleration_structure_khr: PFN_vkCopyMemoryToAccelerationStructureKHR`
- `write_acceleration_structures_properties_khr: PFN_vkWriteAccelerationStructuresPropertiesKHR`
- `cmd_copy_acceleration_structure_khr: PFN_vkCmdCopyAccelerationStructureKHR`
- `cmd_copy_acceleration_structure_to_memory_khr: PFN_vkCmdCopyAccelerationStructureToMemoryKHR`
- `cmd_copy_memory_to_acceleration_structure_khr: PFN_vkCmdCopyMemoryToAccelerationStructureKHR`
- `get_acceleration_structure_device_address_khr: PFN_vkGetAccelerationStructureDeviceAddressKHR`
- `cmd_write_acceleration_structures_properties_khr: PFN_vkCmdWriteAccelerationStructuresPropertiesKHR`
- `get_device_acceleration_structure_compatibility_khr: PFN_vkGetDeviceAccelerationStructureCompatibilityKHR`
- `get_acceleration_structure_build_sizes_khr: PFN_vkGetAccelerationStructureBuildSizesKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



