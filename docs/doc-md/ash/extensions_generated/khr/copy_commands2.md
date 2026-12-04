**ash > extensions_generated > khr > copy_commands2**

# Module: extensions_generated::khr::copy_commands2

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_copy_commands2 device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_copy_commands2 device-level function pointers

---

## ash::extensions_generated::khr::copy_commands2::Device

*Struct*

VK_KHR_copy_commands2 device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn cmd_copy_buffer2(self: &Self, command_buffer: vk::CommandBuffer, copy_buffer_info: &vk::CopyBufferInfo2KHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdCopyBuffer2KHR.html>
- `fn cmd_copy_image2(self: &Self, command_buffer: vk::CommandBuffer, copy_image_info: &vk::CopyImageInfo2KHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdCopyImage2KHR.html>
- `fn cmd_copy_buffer_to_image2(self: &Self, command_buffer: vk::CommandBuffer, copy_buffer_to_image_info: &vk::CopyBufferToImageInfo2KHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdCopyBufferToImage2KHR.html>
- `fn cmd_copy_image_to_buffer2(self: &Self, command_buffer: vk::CommandBuffer, copy_image_to_buffer_info: &vk::CopyImageToBufferInfo2KHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdCopyImageToBuffer2KHR.html>
- `fn cmd_blit_image2(self: &Self, command_buffer: vk::CommandBuffer, blit_image_info: &vk::BlitImageInfo2KHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdBlitImage2KHR.html>
- `fn cmd_resolve_image2(self: &Self, command_buffer: vk::CommandBuffer, resolve_image_info: &vk::ResolveImageInfo2KHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdResolveImage2KHR.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::copy_commands2::DeviceFn

*Struct*

Raw VK_KHR_copy_commands2 device-level function pointers

**Fields:**
- `cmd_copy_buffer2_khr: PFN_vkCmdCopyBuffer2`
- `cmd_copy_image2_khr: PFN_vkCmdCopyImage2`
- `cmd_copy_buffer_to_image2_khr: PFN_vkCmdCopyBufferToImage2`
- `cmd_copy_image_to_buffer2_khr: PFN_vkCmdCopyImageToBuffer2`
- `cmd_blit_image2_khr: PFN_vkCmdBlitImage2`
- `cmd_resolve_image2_khr: PFN_vkCmdResolveImage2`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



