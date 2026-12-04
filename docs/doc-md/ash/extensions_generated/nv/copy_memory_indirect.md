**ash > extensions_generated > nv > copy_memory_indirect**

# Module: extensions_generated::nv::copy_memory_indirect

## Contents

**Structs**

- [`Device`](#device) - VK_NV_copy_memory_indirect device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_NV_copy_memory_indirect device-level function pointers

---

## ash::extensions_generated::nv::copy_memory_indirect::Device

*Struct*

VK_NV_copy_memory_indirect device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn cmd_copy_memory_indirect(self: &Self, command_buffer: vk::CommandBuffer, copy_buffer_address: vk::DeviceAddress, copy_count: u32, stride: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdCopyMemoryIndirectNV.html>
- `fn cmd_copy_memory_to_image_indirect(self: &Self, command_buffer: vk::CommandBuffer, copy_buffer_address: vk::DeviceAddress, stride: u32, dst_image: vk::Image, dst_image_layout: vk::ImageLayout, image_subresources: &[vk::ImageSubresourceLayers])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdCopyMemoryToImageIndirectNV.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::nv::copy_memory_indirect::DeviceFn

*Struct*

Raw VK_NV_copy_memory_indirect device-level function pointers

**Fields:**
- `cmd_copy_memory_indirect_nv: PFN_vkCmdCopyMemoryIndirectNV`
- `cmd_copy_memory_to_image_indirect_nv: PFN_vkCmdCopyMemoryToImageIndirectNV`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



