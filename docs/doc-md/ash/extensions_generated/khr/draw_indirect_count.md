**ash > extensions_generated > khr > draw_indirect_count**

# Module: extensions_generated::khr::draw_indirect_count

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_draw_indirect_count device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_draw_indirect_count device-level function pointers

---

## ash::extensions_generated::khr::draw_indirect_count::Device

*Struct*

VK_KHR_draw_indirect_count device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn cmd_draw_indexed_indirect_count(self: &Self, command_buffer: vk::CommandBuffer, buffer: vk::Buffer, offset: vk::DeviceSize, count_buffer: vk::Buffer, count_buffer_offset: vk::DeviceSize, max_draw_count: u32, stride: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdDrawIndexedIndirectCountKHR.html>
- `fn cmd_draw_indirect_count(self: &Self, command_buffer: vk::CommandBuffer, buffer: vk::Buffer, offset: vk::DeviceSize, count_buffer: vk::Buffer, count_buffer_offset: vk::DeviceSize, max_draw_count: u32, stride: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdDrawIndirectCountKHR.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::draw_indirect_count::DeviceFn

*Struct*

Raw VK_KHR_draw_indirect_count device-level function pointers

**Fields:**
- `cmd_draw_indirect_count_khr: PFN_vkCmdDrawIndirectCount`
- `cmd_draw_indexed_indirect_count_khr: PFN_vkCmdDrawIndexedIndirectCount`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



