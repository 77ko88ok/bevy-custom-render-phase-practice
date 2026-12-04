**ash > extensions_generated > nv > device_generated_commands_compute**

# Module: extensions_generated::nv::device_generated_commands_compute

## Contents

**Structs**

- [`Device`](#device) - VK_NV_device_generated_commands_compute device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_NV_device_generated_commands_compute device-level function pointers

---

## ash::extensions_generated::nv::device_generated_commands_compute::Device

*Struct*

VK_NV_device_generated_commands_compute device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn get_pipeline_indirect_memory_requirements(self: &Self, create_info: &vk::ComputePipelineCreateInfo, memory_requirements: & mut vk::MemoryRequirements2)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPipelineIndirectMemoryRequirementsNV.html>
- `fn cmd_update_pipeline_indirect_buffer(self: &Self, command_buffer: vk::CommandBuffer, pipeline_bind_point: vk::PipelineBindPoint, pipeline: vk::Pipeline)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdUpdatePipelineIndirectBufferNV.html>
- `fn get_pipeline_indirect_device_address(self: &Self, info: &vk::PipelineIndirectDeviceAddressInfoNV) -> vk::DeviceAddress` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPipelineIndirectDeviceAddressNV.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::nv::device_generated_commands_compute::DeviceFn

*Struct*

Raw VK_NV_device_generated_commands_compute device-level function pointers

**Fields:**
- `get_pipeline_indirect_memory_requirements_nv: PFN_vkGetPipelineIndirectMemoryRequirementsNV`
- `cmd_update_pipeline_indirect_buffer_nv: PFN_vkCmdUpdatePipelineIndirectBufferNV`
- `get_pipeline_indirect_device_address_nv: PFN_vkGetPipelineIndirectDeviceAddressNV`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



